//! `CommonSubexpressionElimination`：公共子表达式消除（对应 MLIR 的 `-cse`）。
//!
//! - 按支配关系分作用域做值编号：块内自上而下，多块区域沿支配树向下继承；进入 `IsIsolatedFromAbove` 的 op 时换一张新表。
//! - 两个 op 相同：同一种 op、同样的操作数、属性、props、结果类型；没有 region、没有 successor、不是终结符。
//! - 副作用查注册表（[`MemEffects`]，op 声明的访存事实）：没有副作用的 op 随处可合并；只读的 op 只与同一块里、
//!   中间没有写的前一个相同 op 合并；其余不合并。
//! - 与 MLIR 一样，顺带删掉遇到的 trivially dead 的 op。


use core::hash::{BuildHasher, BuildHasherDefault};

use mlircontext::{Context, IdHasher, IdMap, IdSet, OpId, RegionId, Traits, ValueId};
use smallvec::SmallVec;
use mlirformat::{AccessKind, Dialects, Exec, SsaCfg};

use moremath::DomTree;
use crate::passes::manager::{isolated_children, run_each};
use crate::alias::MemEffects;
use crate::{Pass, PassCx, PassError};

/// 公共子表达式消除
#[derive(Default)]
pub struct CommonSubexpressionElimination;

impl CommonSubexpressionElimination {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for CommonSubexpressionElimination {
    fn name(&self) -> &str {
        "cse"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        // 多线程时，直接子 op 中隔离的（函数一类）先各自借出并行处理：进入隔离的 op 本来就换新表，互不影响；
        // 之后这里的遍历仍按原顺序判断它们是否 trivially dead，但不再进入
        // 单线程也同样先逐个借出处理（不看线程数），任何线程数产物逐字节相同
        let mut skip = IdSet::default();
        let children = isolated_children(cx.ctx(), ssa, op);
        if children.len() > 1 {
            run_each(self, cx, ssa, children.clone(), exec)?;
            skip.extend(children);
        }
        eliminate(cx.dialects(), cx.ctx(), ssa, op, &skip);
        Ok(())
    }

    /// 成组按函数跑完各函数之后：模块顶层再消除一遍，不进入各函数（顶层没人用的常量等）
    fn run_top<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        let skip: IdSet<OpId> = isolated_children(cx.ctx(), ssa, op).into_iter().collect();
        eliminate(cx.dialects(), cx.ctx(), ssa, op, &skip);
        Ok(())
    }
}

/// 在 `op` 之下消除一遍（单线程，不进入 `skip` 里的 op）；有改动返回 `true`。规范化的 `cse-between-iterations` 也用它
pub(super) fn eliminate(effects: &Dialects, ctx: &Context, ssa: &mut SsaCfg<'_>, op: OpId, skip: &IdSet<OpId>) -> bool {
    let mut w = Walk { effects, ctx, skip, changed: false };
    w.regions(ssa, op, &mut Table::default());
    w.changed
}

/// 分作用域的表：键（op 编号、操作数）→ 先出现的 op；`log` 记录插入顺序，退出作用域时撤销
#[derive(Default)]
struct Table {
    map: IdMap<Key, SmallVec<[OpId; 1]>>,
    log: Vec<Key>,
}

/// 表的键：op 编号、属性的散列与操作数（没有属性这一项时，不同的常量全在一个键下逐个比，常量多时是平方级的）。操作数多是一两个，放栈上（编译速度：原来每登记一个 op 分配三次——键、键的副本、候选表）
type Key = (u32, u64, SmallVec<[ValueId; 4]>);

impl Table {
    fn mark(&self) -> usize {
        self.log.len()
    }

    fn undo(&mut self, mark: usize) {
        while self.log.len() > mark {
            let k = self.log.pop().expect("log");
            if let Some(v) = self.map.get_mut(&k) {
                v.pop();
                if v.is_empty() {
                    self.map.remove(&k);
                }
            }
        }
    }

    fn push(&mut self, key: Key, op: OpId) {
        self.map.entry(key.clone()).or_default().push(op);
        self.log.push(key);
    }
}

struct Walk<'t> {
    effects: &'t Dialects,
    ctx: &'t Context,
    /// 已经各自处理过的隔离子 op：不再进入
    skip: &'t IdSet<OpId>,
    /// 删过 op
    changed: bool,
}

impl Walk<'_> {
    /// `op` 的各个 region
    fn regions(&mut self, ssa: &mut SsaCfg<'_>, op: OpId, t: &mut Table) {
        for r in ssa.op(op).regions().to_vec() {
            self.region(ssa, r, t);
        }
    }

    fn region(&mut self, ssa: &mut SsaCfg<'_>, r: RegionId, t: &mut Table) {
        let blocks = ssa.region(r).blocks().to_vec();
        if blocks.is_empty() {
            return;
        }
        if blocks.len() == 1 {
            let m = t.mark();
            self.block(ssa, blocks[0], t);
            t.undo(m);
            return;
        }
        // 多块：沿支配树先序走，每个块一个作用域，继承支配者的表；不可达的块不处理
        // 块 → 序号（同一块出现多次时取第一次，同原来的线性 position）
        let mut index: IdMap<mlircontext::BlockId, usize> = IdMap::default();
        for (i, &b) in blocks.iter().enumerate() {
            index.entry(b).or_insert(i);
        }
        let succs: Vec<Vec<usize>> = blocks
            .iter()
            .map(|&b| ssa.block(b).last_op().map_or_else(Vec::new, |o| ssa.op(o).successors().iter().filter_map(|s| index.get(s).copied()).collect()))
            .collect();
        let tree = DomTree::new(&succs[..], 0);
        self.dom_walk(ssa, &blocks, &tree, 0, t);
    }

    fn dom_walk(&mut self, ssa: &mut SsaCfg<'_>, blocks: &[mlircontext::BlockId], tree: &DomTree, i: usize, t: &mut Table) {
        let m = t.mark();
        self.block(ssa, blocks[i], t);
        for &c in tree.children(i) {
            self.dom_walk(ssa, blocks, tree, c, t);
        }
        t.undo(m);
    }

    fn block(&mut self, ssa: &mut SsaCfg<'_>, b: mlircontext::BlockId, t: &mut Table) {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for o in ops {
            if !ssa.op(o).exists() {
                continue;
            }
            if self.effects.trivially_dead(self.ctx, ssa, o) {
                ssa.op_mut(o).erase();
                self.changed = true;
                continue;
            }
            if !ssa.op(o).regions().is_empty() {
                if self.skip.contains(&o) {
                    continue;
                }
                if self.ctx.has_trait(ssa.op(o).data(), Traits::IS_ISOLATED_FROM_ABOVE) {
                    self.regions(ssa, o, &mut Table::default());
                } else {
                    self.regions(ssa, o, t);
                }
                continue;
            }
            self.simplify(ssa, o, t);
        }
    }

    /// 与表里相同的 op 合并，否则登记
    fn simplify(&mut self, ssa: &mut SsaCfg<'_>, o: OpId, t: &mut Table) {
        let op = ssa.op(o).data();
        let Some(kind) = op.kind() else { return };
        if ssa.op(o).results().is_empty() || !ssa.op(o).successors().is_empty() || self.ctx.has_trait(op, Traits::IS_TERMINATOR) {
            return;
        }
        // 结果在定死的寄存器里（条件标志、物理寄存器）：之间可能被别的 op 改写，不能合并
        if ssa.op(o).results().iter().any(|&r| super::fixed_register(ssa.value(r).ty())) {
            return;
        }
        let Some(effects) = self.effects.effects(self.ctx, ssa, o) else { return };
        // 只读缺省内存的才能合并；易变状态（计数器等）的读每次都不同
        if effects.iter().any(|e| !e.is_memory_read()) {
            return;
        }
        let read_only = !effects.is_empty();
        // 可交换的 op 不看操作数顺序（同 MLIR `OperationEquivalence`：操作数排序后再比）
        let mut operands: SmallVec<[ValueId; 4]> = SmallVec::from_slice(ssa.op(o).operands());
        if self.ctx.has_trait(op, Traits::IS_COMMUTATIVE) {
            operands.sort_unstable();
        }
        let key = (kind, BuildHasherDefault::<IdHasher>::default().hash_one((op.props(), op.attrs())), operands);
        let found = t
            .map
            .get(&key)
            .and_then(|cs| cs.iter().rev().copied().find(|&c| same(ssa, c, o) && (!read_only || self.no_write_between(ssa, c, o))));
        match found {
            Some(c) => {
                let (old, new): (SmallVec<[ValueId; 2]>, SmallVec<[ValueId; 2]>) = (SmallVec::from_slice(ssa.op(o).results()), SmallVec::from_slice(ssa.op(c).results()));
                for (a, b) in old.into_iter().zip(new) {
                    ssa.value_mut(a).replace_all_uses(b);
                }
                ssa.op_mut(o).erase();
                self.changed = true;
            }
            None => t.push(key, o),
        }
    }

    /// `a` 与 `b` 在同一块里，`a` 在前，中间的 op 都不写内存
    fn no_write_between(&self, ssa: &SsaCfg<'_>, a: OpId, b: OpId) -> bool {
        if ssa.op(a).parent_block() != ssa.op(b).parent_block() {
            return false;
        }
        let mut x = ssa.op(a).next();
        while let Some(o) = x
            && o != b
        {
            match self.effects.effects(self.ctx, ssa, o) {
                Some(es) if es.iter().all(|e| e.kind == AccessKind::Read || e.kind == AccessKind::Alloc) => {}
                _ => return false,
            }
            x = ssa.op(o).next();
        }
        x == Some(b)
    }
}

/// 两个同种、同操作数的 op 其余部分也相同
fn same(ssa: &SsaCfg<'_>, a: OpId, b: OpId) -> bool {
    let (x, y) = (ssa.op(a).data(), ssa.op(b).data());
    x.same_attrs(y) && x.result_types() == y.result_types()
}

#[cfg(test)]
mod tests {
    use alloc::string::String;
    use alloc::vec::Vec;

    use mlircontext::Context;
    use mlirformat::dialects::{arith, builtin, func};
    use mlirformat::{Dialect, Dialects};

    use super::*;
    use crate::PassManager;

    fn setup() -> (Context, Dialects) {
        let mut b = builtin::BuiltinDialect::default();
        b.register_op::<builtin::ModuleOp>();
        let mut f = func::FuncDialect::default();
        f.register_op::<func::FuncOp>();
        f.register_op::<func::Return>();
        f.register_op::<func::Call>();
        let mut a = arith::ArithDialect::default();
        a.register_op::<arith::Constant>();
        a.register_op::<arith::AddI>();
        a.register_op::<arith::AddF>();
        a.register_op::<arith::MulI>();
        let mut d = Dialects::new();
        d.add(b);
        d.add(f);
        d.add(a);
        let mut ctx = Context::new();
        d.declare_traits(&mut ctx);
        (ctx, d)
    }

    fn run(pm: PassManager, src: &str) -> String {
        let (ctx, ds) = setup();
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        pm.run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 相同的常量与运算合并，属性不同的不合并
    #[test]
    fn merges_equal_ops() {
        let src = "func.func @f(%arg0: i32) -> i32 {
  %c1_i32 = arith.constant 1 : i32
  %c1_i32_0 = arith.constant 1 : i32
  %c2_i32 = arith.constant 2 : i32
  %0 = arith.addi %arg0, %c1_i32 : i32
  %1 = arith.addi %arg0, %c1_i32_0 : i32
  %2 = arith.muli %0, %1 : i32
  %3 = arith.muli %2, %c2_i32 : i32
  return %3 : i32
}
";
        let want = "func.func @f(%arg0: i32) -> i32 {
  %c1_i32 = arith.constant 1 : i32
  %c2_i32 = arith.constant 2 : i32
  %0 = arith.addi %arg0, %c1_i32 : i32
  %1 = arith.muli %0, %0 : i32
  %2 = arith.muli %1, %c2_i32 : i32
  return %2 : i32
}
";
        assert_eq!(run(PassManager::on("func.func").add(CommonSubexpressionElimination::new()), src), want);
    }

    /// 浮点常量按位比：正负零、位型不同的 NaN 都不合并，位型相同的才合并
    #[test]
    fn float_constants_by_bits() {
        let consts = |vs: &[&str]| {
            let lines: Vec<String> = vs.iter().enumerate().map(|(i, v)| alloc::format!("  %a{i} = arith.constant {v} : f32\n  %b{i} = arith.addf %arg0, %a{i} : f32\n  call @h(%b{i}) : (f32) -> ()\n")).collect();
            let out = run(PassManager::new().add(CommonSubexpressionElimination::new()), &alloc::format!("func.func private @h(f32)\nfunc.func @f(%arg0: f32) {{\n{}  return\n}}\n", lines.concat()));
            out.matches("arith.constant").count()
        };
        assert_eq!(consts(&["0.0", "-0.0", "0x7FC00000", "0x7FC00001", "0xFFC00000"]), 5);
        assert_eq!(consts(&["0.0", "0.0", "-0.0", "-0.0", "0x7FC00001", "0x7FC00001"]), 3);
    }

    /// 有副作用的 op 不合并
    #[test]
    fn keeps_side_effects() {
        let src = "func.func @g() -> i32
func.func @f() -> i32 {
  %0 = call @g() : () -> i32
  %1 = call @g() : () -> i32
  %2 = arith.addi %0, %1 : i32
  return %2 : i32
}
";
        assert_eq!(run(PassManager::on("func.func").add(CommonSubexpressionElimination::new()), src), src);
    }

    /// 隔离的 op（func.func）里不复用外面的值
    #[test]
    fn isolated_from_above() {
        let src = "module {
  %c1_i32 = arith.constant 1 : i32
  func.func @f() -> i32 {
    %c1_i32_0 = arith.constant 1 : i32
    return %c1_i32_0 : i32
  }
  func.func @g() -> i32 {
    %c1_i32_0 = arith.constant 1 : i32
    return %c1_i32_0 : i32
  }
}
";
        let out = run(PassManager::on("builtin.module").add(CommonSubexpressionElimination::new()), src);
        assert_eq!(out.matches("arith.constant 1").count(), 2, "{out}");
    }

    /// 菱形：入口支配全部，两个分支互不支配，汇合点由入口直接支配；入口与不可达的节点没有直接支配者
    #[test]
    fn dominators() {
        let succs = vec![vec![1, 2], vec![3], vec![3], vec![], vec![3]];
        let t = DomTree::new(&succs[..], 0);
        assert_eq!((0..5).map(|i| t.idom(i)).collect::<Vec<_>>(), vec![None, Some(0), Some(0), Some(0), None]);
        assert!(!t.reachable(4));
        // 循环：0 → 1 → 2 → 1，2 → 3
        let succs = vec![vec![1], vec![2], vec![1, 3], vec![]];
        let t = DomTree::new(&succs[..], 0);
        assert_eq!((0..4).map(|i| t.idom(i)).collect::<Vec<_>>(), vec![None, Some(0), Some(1), Some(2)]);
    }
}
