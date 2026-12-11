//! `Mem2Reg`：把可提升的内存槽换成 SSA 值（MLIR 的 `mem2reg`）。
//!
//! 对 op 内部每个分配 op（查 pass 保存的 [`PromoteTable`]）：
//! 1. 槽的每个使用者都是同一 region 里登记过的访存 op、用法可提升，且都在可达块里，才提升。
//! 2. 写过槽的块（分配所在的块算一次写，写入初值）的迭代支配边界里、槽在入口处活着的块，各加一个块参数（剪枝的 SSA）。
//!    给这些块传参的前驱终结符都要在 [`BranchTable`] 里登记（能改传给后继的操作数），否则不提升。
//! 3. 沿支配树走：读换成当前值，写更新当前值，读写都删掉；进入加了参数的块时当前值换成块参数，前驱分支补上传出的当前值。
//! 4. 删掉分配；初值（建在 region 入口块开头）没人用时也删掉。
//!
//! 不跨 region：槽在嵌套 region 里被用到的（如 `scf.for` 体内）不提升。

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, OpId, Type, ValueId};
use mlirformat::{At, Exec, SsaCfg};

use super::dominance::Dominators;
use crate::behaviors::Access;
use crate::{BranchTable, Pass, PassCx, PassError, PromoteTable};

/// 内存槽提升为 SSA 值
pub struct Mem2Reg {
    promote: PromoteTable,
    branch: BranchTable,
}

impl Default for Mem2Reg {
    fn default() -> Self {
        Self { promote: PromoteTable::upstream(), branch: BranchTable::upstream() }
    }
}

impl Mem2Reg {
    /// 登记了上游方言实现的 mem2reg
    pub fn new() -> Self {
        Self::default()
    }

    /// 槽表：外部扩展在这里登记自己的分配 / 访存 op
    pub fn promote_mut(&mut self) -> &mut PromoteTable {
        &mut self.promote
    }

    /// 分支表：外部扩展在这里登记自己的分支 op
    pub fn branch_mut(&mut self) -> &mut BranchTable {
        &mut self.branch
    }
}

impl Pass for Mem2Reg {
    fn name(&self) -> &str {
        "mem2reg"
    }

    fn run<'a>(&self, _cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        let allocs: Vec<OpId> = ssa.op(op).preorder().skip(1).filter(|&o| self.promote.slot(ssa, o).is_some()).collect();
        for a in allocs {
            if ssa.op(a).exists() {
                self.promote_one(ssa, a);
            }
        }
        Ok(())
    }
}

/// 一个槽的提升计划：检查都通过后才动 IR
struct Plan {
    alloc: OpId,
    slot: ValueId,
    elem: Type<'static>,
    blocks: Vec<BlockId>,
    /// 各块的后继（块序号）
    succs: Vec<Vec<usize>>,
    /// 要加块参数的块
    phi: Vec<bool>,
}

impl Mem2Reg {
    /// 提升分配 op `alloc` 的槽；不可提升时什么都不改
    fn promote_one(&self, ssa: &mut SsaCfg<'_>, alloc: OpId) {
        let Some(plan) = self.plan(ssa, alloc) else { return };
        let Some(init) = self.promote.default_value(ssa, alloc, At::Start(plan.blocks[0]), &plan.elem) else { return };
        self.rewrite(ssa, &plan, init);
        ssa.op_mut(plan.alloc).erase();
        if let Some(d) = ssa.value(init).defining_op()
            && !ssa.value(init).has_uses()
        {
            ssa.op_mut(d).erase();
        }
    }

    fn plan(&self, ssa: &SsaCfg<'_>, alloc: OpId) -> Option<Plan> {
        let (slot, elem) = self.promote.slot(ssa, alloc)?;
        let home = ssa.op(alloc).parent_block()?;
        let region = ssa.block(home).parent()?;
        let blocks = ssa.region(region).blocks().to_vec();
        let index: BTreeMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
        // 使用者都在本 region 的块里、都是可提升的访存
        for u in ssa.value(slot).uses() {
            let b = ssa.op(u.op).parent_block()?;
            index.get(&b)?;
            self.promote.access(ssa, u.op, slot)?;
        }
        let succs: Vec<Vec<usize>> = blocks
            .iter()
            .map(|&b| ssa.block(b).last_op().map_or_else(Vec::new, |t| ssa.op(t).successors().iter().filter_map(|s| index.get(s).copied()).collect()))
            .collect();
        let dom = Dominators::new(&succs);
        let n = blocks.len();
        // 各块：有没有写（分配算写）、入口处第一次访问是不是读
        let mut stores = vec![false; n];
        let mut load_first = vec![false; n];
        for (i, &b) in blocks.iter().enumerate() {
            let mut seen = false;
            for o in ssa.block(b).ops() {
                let acc = if o == alloc { Some(Access::Store(slot)) } else if ssa.op(o).operands().contains(&slot) { self.promote.access(ssa, o, slot) } else { None };
                let Some(acc) = acc else { continue };
                if dom.idom[i].is_none() {
                    return None;
                }
                if !seen {
                    load_first[i] = matches!(acc, Access::Load(_));
                    seen = true;
                }
                if matches!(acc, Access::Store(_)) {
                    stores[i] = true;
                }
            }
        }
        // 入口处活着：入口先读，或没写过且某个后继入口处活着
        let mut live = load_first.clone();
        let mut changed = true;
        while changed {
            changed = false;
            for i in 0..n {
                if !live[i] && !stores[i] && succs[i].iter().any(|&s| live[s]) {
                    live[i] = true;
                    changed = true;
                }
            }
        }
        // 迭代支配边界（只留入口处活着的）
        let df = dom.frontiers(&succs);
        let mut phi = vec![false; n];
        let mut work: Vec<usize> = (0..n).filter(|&i| stores[i]).collect();
        while let Some(d) = work.pop() {
            for &f in &df[d] {
                if !phi[f] && live[f] {
                    phi[f] = true;
                    work.push(f);
                }
            }
        }
        // 给加参数的块传参的前驱都得能改
        for (i, &b) in blocks.iter().enumerate() {
            if dom.idom[i].is_none() || !succs[i].iter().any(|&s| phi[s]) {
                continue;
            }
            let t = ssa.block(b).last_op()?;
            if !self.branch.is_branch(ssa, t) {
                return None;
            }
        }
        Some(Plan { alloc, slot, elem, blocks, succs, phi })
    }

    /// 沿支配树改写：读换成当前值，写更新当前值；`init` 是槽的初值
    fn rewrite(&self, ssa: &mut SsaCfg<'_>, plan: &Plan, init: ValueId) {
        let n = plan.blocks.len();
        let args: Vec<Option<ValueId>> = (0..n).map(|i| plan.phi[i].then(|| ssa.block_mut(plan.blocks[i]).add_arg(plan.elem.clone(), None))).collect();
        let dom = Dominators::new(&plan.succs);
        let children = dom.children();
        // （块序号，进入时的当前值）；分配之前没有当前值
        let mut stack: Vec<(usize, Option<ValueId>)> = vec![(0, None)];
        while let Some((i, mut cur)) = stack.pop() {
            let b = plan.blocks[i];
            if let Some(a) = args[i] {
                cur = Some(a);
            }
            let ops: Vec<OpId> = ssa.block(b).ops().collect();
            for o in ops {
                if o == plan.alloc {
                    cur = Some(init);
                    continue;
                }
                if !ssa.op(o).operands().contains(&plan.slot) {
                    continue;
                }
                match self.promote.access(ssa, o, plan.slot) {
                    Some(Access::Load(r)) => {
                        ssa.value_mut(r).replace_all_uses(cur.unwrap_or(init));
                        ssa.op_mut(o).erase();
                    }
                    Some(Access::Store(v)) => {
                        cur = Some(v);
                        ssa.op_mut(o).erase();
                    }
                    None => {}
                }
            }
            // 后继里加了参数的：分支补上传出的当前值
            if let Some(t) = ssa.block(b).last_op() {
                let targets: Vec<BlockId> = ssa.op(t).successors().to_vec();
                for (k, s) in targets.iter().enumerate() {
                    let Some(si) = plan.blocks.iter().position(|x| x == s) else { continue };
                    if !plan.phi[si] {
                        continue;
                    }
                    let mut vs = self.branch.operands(ssa, t, k).unwrap_or_default();
                    vs.push(cur.unwrap_or(init));
                    let ok = self.branch.set_operands(ssa, t, k, vs);
                    debug_assert!(ok, "mem2reg：改不了 `{}` 传给后继的实参", ssa.op(t).name());
                }
            }
            for &c in &children[i] {
                stack.push((c, cur));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::dialects::{arith, cf, func, memref, ub};
    use mlirformat::Dialects;

    use super::*;
    use crate::PassManager;

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(func::FuncDialect::all());
        ds.add(arith::ArithDialect::all());
        ds.add(cf::CfDialect::all());
        ds.add(memref::MemrefDialect::all());
        ds.add(ub::UbDialect::all());
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::on("func.func").add(Mem2Reg::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 一个块里先写后读：读换成写入的值，槽和初值都删掉
    #[test]
    fn straight_line() {
        let src = "func.func @f(%arg0: i32) -> i32 {
  %alloca = memref.alloca() : memref<i32>
  memref.store %arg0, %alloca[] : memref<i32>
  %0 = memref.load %alloca[] : memref<i32>
  return %0 : i32
}
";
        let want = "func.func @f(%arg0: i32) -> i32 {
  return %arg0 : i32
}
";
        assert_eq!(run(src), want);
    }

    /// 没写过就读：读到初值 `ub.poison`（建在入口块开头）
    #[test]
    fn load_default() {
        let src = "func.func @f() -> f32 {
  %alloca = memref.alloca() : memref<1xf32>
  %c0 = arith.constant 0 : index
  %0 = memref.load %alloca[%c0] : memref<1xf32>
  return %0 : f32
}
";
        let want = "func.func @f() -> f32 {
  %0 = ub.poison : f32
  %c0 = arith.constant 0 : index
  return %0 : f32
}
";
        assert_eq!(run(src), want);
    }

    /// 两路各写一次，汇合处读：汇合块加一个参数，两边分支各传自己写的值
    #[test]
    fn diamond() {
        let src = "func.func @f(%arg0: i1, %arg1: i32, %arg2: i32) -> i32 {
  %alloca = memref.alloca() : memref<i32>
  cf.cond_br %arg0, ^bb1, ^bb2
^bb1:  // pred: ^bb0
  memref.store %arg1, %alloca[] : memref<i32>
  cf.br ^bb3
^bb2:  // pred: ^bb0
  memref.store %arg2, %alloca[] : memref<i32>
  cf.br ^bb3
^bb3:  // 2 preds: ^bb1, ^bb2
  %0 = memref.load %alloca[] : memref<i32>
  return %0 : i32
}
";
        let want = "func.func @f(%arg0: i1, %arg1: i32, %arg2: i32) -> i32 {
  cf.cond_br %arg0, ^bb1, ^bb2
^bb1:  // pred: ^bb0
  cf.br ^bb3(%arg1 : i32)
^bb2:  // pred: ^bb0
  cf.br ^bb3(%arg2 : i32)
^bb3(%0: i32):  // 2 preds: ^bb1, ^bb2
  return %0 : i32
}
";
        assert_eq!(run(src), want);
    }

    /// 循环：循环头加参数，入口传初值 poison，回边传新值；出口的读用循环头的参数
    #[test]
    fn loop_header() {
        let src = "func.func @f(%arg0: i32) -> i32 {
  %c1_i32 = arith.constant 1 : i32
  %alloca = memref.alloca() : memref<i32>
  cf.br ^bb1
^bb1:  // 2 preds: ^bb0, ^bb1
  %0 = memref.load %alloca[] : memref<i32>
  %1 = arith.addi %0, %c1_i32 : i32
  memref.store %1, %alloca[] : memref<i32>
  %2 = arith.cmpi slt, %1, %arg0 : i32
  cf.cond_br %2, ^bb1, ^bb2
^bb2:  // pred: ^bb1
  %3 = memref.load %alloca[] : memref<i32>
  return %3 : i32
}
";
        let want = "func.func @f(%arg0: i32) -> i32 {
  %0 = ub.poison : i32
  %c1_i32 = arith.constant 1 : i32
  cf.br ^bb1(%0 : i32)
^bb1(%1: i32):  // 2 preds: ^bb0, ^bb1
  %2 = arith.addi %1, %c1_i32 : i32
  %3 = arith.cmpi slt, %2, %arg0 : i32
  cf.cond_br %3, ^bb1(%2 : i32), ^bb2
^bb2:  // pred: ^bb1
  return %2 : i32
}
";
        assert_eq!(run(src), want);
    }

    /// 不能提升的不动：多个元素的槽；槽被当作值传出去
    #[test]
    fn not_promotable() {
        let src = "func.func @f(%arg0: i32) -> memref<i32> {
  %c0 = arith.constant 0 : index
  %alloca = memref.alloca() : memref<2xi32>
  memref.store %arg0, %alloca[%c0] : memref<2xi32>
  %0 = memref.load %alloca[%c0] : memref<2xi32>
  %alloca_0 = memref.alloca() : memref<i32>
  memref.store %0, %alloca_0[] : memref<i32>
  return %alloca_0 : memref<i32>
}
";
        assert_eq!(run(src), src);
    }

    /// 通用格式读入的 `cf.switch`（分组须经结构体整理，否则改不了它传给后继的实参）：各分支给合流块补上实参
    #[test]
    fn generic_switch() {
        let src = r#"func.func @f(%arg0: i32, %arg1: i32) -> i32 {
  %c7 = arith.constant 7 : i32
  %alloca = memref.alloca() : memref<i32>
  memref.store %arg1, %alloca[] : memref<i32>
  "cf.switch"(%arg0)[^bb2, ^bb1, ^bb2] <{case_operand_segments = array<i32: 0, 0>, case_values = dense<[0, 1]> : vector<2xi32>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i32) -> ()
^bb1:
  memref.store %c7, %alloca[] : memref<i32>
  cf.br ^bb2
^bb2:
  %0 = memref.load %alloca[] : memref<i32>
  return %0 : i32
}
"#;
        let want = "func.func @f(%arg0: i32, %arg1: i32) -> i32 {
  %c7_i32 = arith.constant 7 : i32
  cf.switch %arg0 : i32, [
    default: ^bb2(%arg1 : i32),
    0: ^bb1,
    1: ^bb2(%arg1 : i32)
  ]
^bb1:  // pred: ^bb0
  cf.br ^bb2(%c7_i32 : i32)
^bb2(%0: i32):  // 3 preds: ^bb0, ^bb0, ^bb1
  return %0 : i32
}
";
        assert_eq!(run(src), want);
    }
}
