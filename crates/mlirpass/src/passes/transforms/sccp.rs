//! `Sccp`：稀疏条件常量传播（MLIR 的 `-sccp`，`SCCP.cpp` + `DeadCodeAnalysis` + `SparseConstantPropagation`）。
//!
//! 分析在 [`ConstProp`]。
//!
//! 改写（同上游 `rewrite`）：按块（先外后内）逐个 op，常量结果换成物化出的常量（放在最近的隔离 op 入口块开头，
//! 同方言、同值、同类型的只做一个；后做的放在前面），结果全换掉且可以删的 op 删掉；块参数同样换。不删死块。

use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, BlockId, Context, IdMap, OpId, Traits, Ty, TypeData, ValueId};
use mlircontext::{At, StaticSingleAssignment};
use mlirformat::Dialects;

use crate::analysis::{ConstProp, Lat};
use crate::behaviors::MemEffects;
use crate::{Behaviors, Pass, PassCx, PassError};

/// 稀疏条件常量传播
pub struct Sccp {
    behaviors: Behaviors,
}

impl Default for Sccp {
    fn default() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl Sccp {
    pub fn new() -> Self {
        Self::default()
    }

    /// 行为表：外部方言在这里登记折叠、跳转、region 分支，sccp 才看得懂它们的 op
    pub fn behaviors_mut(&mut self) -> &mut Behaviors {
        &mut self.behaviors
    }

    pub(super) fn behaviors(&self) -> &Behaviors {
        &self.behaviors
    }
}

impl Pass for Sccp {
    fn name(&self) -> &str {
        "sccp"
    }

    /// 顶层没有 module 时也要包一层，才能跨函数传播
    fn needs_symbol_table(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ctx = cx.ctx();
        let lat = {
            let mut s = ConstProp::new(ctx, &self.behaviors, ssa);
            s.run(ctx, op);
            s.lat
        };
        Rewrite { ctx, dialects: cx.dialects(), b: &self.behaviors, root: op, lat, made: IdMap::default() }.run(ssa, op);
        Ok(())
    }
}

/// 改写：常量换成物化出的常量 op
struct Rewrite<'s, 'a> {
    ctx: &'s Context,
    dialects: &'s Dialects,
    b: &'s Behaviors,
    root: OpId,
    lat: IdMap<ValueId, Lat>,
    /// 插入块 → 做过的常量（方言, 值, 类型, 结果）
    made: IdMap<BlockId, Vec<(String, Attr, Ty, ValueId)>>,
}

impl<'s, 'a> Rewrite<'s, 'a> {
    fn run(&mut self, ssa: &mut StaticSingleAssignment<'_>, root: OpId) {
        let mut work: Vec<BlockId> = Vec::new();
        let push = |ssa: &StaticSingleAssignment<'_>, o: OpId, work: &mut Vec<BlockId>| {
            for &r in ssa.op(o).regions() {
                work.extend(ssa.region(r).blocks().iter().rev());
            }
        };
        push(ssa, root, &mut work);
        while let Some(b) = work.pop() {
            let ops: Vec<OpId> = ssa.block(b).ops().collect();
            for o in ops {
                if !ssa.op(o).exists() {
                    continue;
                }
                let results = ssa.op(o).results().to_vec();
                let mut all = !results.is_empty();
                for r in results {
                    all &= self.replace(ssa, r, b);
                }
                if all && self.dialects.would_be_trivially_dead(self.ctx, ssa, o) {
                    ssa.op_mut(o).erase();
                    continue;
                }
                push(ssa, o, &mut work);
            }
            for a in ssa.block(b).args().to_vec() {
                self.replace(ssa, a, b);
            }
        }
    }

    /// 块 `b` 外面最近的隔离 op（或 pass 所在的 op）第一个 region 的入口块
    fn insertion_block(&self, ssa: &StaticSingleAssignment<'_>, mut b: BlockId) -> Option<BlockId> {
        loop {
            let op = ssa.region(ssa.block(b).parent()?).parent()?;
            if op == self.root || self.ctx.has_trait(ssa.op(op).data(), Traits::IS_ISOLATED_FROM_ABOVE) {
                return ssa.region(*ssa.op(op).regions().first()?).blocks().first().copied();
            }
            b = ssa.op(op).parent_block()?;
        }
    }

    /// 把常量值 `v` 换成物化出的常量（`at`：`v` 所在的块，用来找插入块）；换了返回 `true`
    fn replace(&mut self, ssa: &mut StaticSingleAssignment<'_>, v: ValueId, at: BlockId) -> bool {
        let Some(Lat::Const(a, dialect)) = self.lat.get(&v) else { return false };
        let Some(ib) = self.insertion_block(ssa, at) else { return false };
        let ty_id = ssa.value(v).ty();
        let ty = ssa.value(v).ty().clone();
        let made = self.made.entry(ib).or_default();
        let c = match made.iter().find(|m| m.0 == *dialect && m.1 == *a && m.2 == ty) {
            Some(m) => m.3,
            None => {
                let Some((name, st)) = self.b.fold().materialize(ssa, dialect, *a, ty_id) else { return false };
                let c = self.dialects.create_state(ssa, name, st, At::Start(ib));
                if !self.ctx.has_trait(ssa.op(c).data(), Traits::CONSTANT_LIKE) || ssa.op(c).results().len() != 1 {
                    ssa.op_mut(c).erase();
                    return false;
                }
                let r = ssa.op(c).results()[0];
                made.push((dialect.clone(), a.clone(), ty, r));
                r
            }
        };
        if c != v {
            ssa.value_mut(v).replace_all_uses(c);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::PassManager;

    fn run(ctx: &Context, src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Func));
        ds.add(dialect!(Arith));
        ds.add(dialect!(Cf));
        ds.add(dialect!(Scf));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(Sccp::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 与 `mlir-opt --sccp` 的输出一致：只走一条边的分支、块参数、跨函数（private 函数的实参与返回值）、
    /// scf.if 两边不同的值不定；新做的常量放在函数入口块开头（后做的在前），原来的常量删掉
    #[test]
    fn matches_mlir_opt() {
        let src = r#"module {
  func.func private @callee(%a: i32) -> i32 {
    %c = arith.constant 2 : i32
    %r = arith.muli %a, %c : i32
    return %r : i32
  }
  func.func @f(%x: i32, %p: i1) -> (i32, i32, i32) {
    %t = arith.constant true
    %one = arith.constant 1 : i32
    %five = arith.constant 5 : i32
    cf.cond_br %t, ^b1, ^b2(%x : i32)
  ^b1:
    cf.br ^b2(%one : i32)
  ^b2(%v: i32):
    %s = arith.addi %v, %five : i32
    %k = func.call @callee(%five) : (i32) -> i32
    %y = scf.if %p -> i32 {
      scf.yield %s : i32
    } else {
      %z = arith.subi %k, %five : i32
      cf.assert %p, "x"
      scf.yield %z : i32
    }
    return %s, %k, %y : i32, i32, i32
  }
}
"#;
        let want = r#"module {
  func.func private @callee(%arg0: i32) -> i32 {
    %c5_i32 = arith.constant 5 : i32
    %c10_i32 = arith.constant 10 : i32
    %c2_i32 = arith.constant 2 : i32
    return %c10_i32 : i32
  }
  func.func @f(%arg0: i32, %arg1: i1) -> (i32, i32, i32) {
    %c10_i32 = arith.constant 10 : i32
    %c6_i32 = arith.constant 6 : i32
    %c5_i32 = arith.constant 5 : i32
    %c1_i32 = arith.constant 1 : i32
    %true = arith.constant true
    cf.cond_br %true, ^bb1, ^bb2(%arg0 : i32)
  ^bb1:  // pred: ^bb0
    cf.br ^bb2(%c1_i32 : i32)
  ^bb2(%0: i32):  // 2 preds: ^bb0, ^bb1
    %1 = call @callee(%c5_i32) : (i32) -> i32
    %2 = scf.if %arg1 -> (i32) {
      scf.yield %c6_i32 : i32
    } else {
      cf.assert %arg1, "x"
      scf.yield %c5_i32 : i32
    }
    return %c6_i32, %c10_i32, %2 : i32, i32, i32
  }
}
"#;
        assert_eq!(run(src), want);
    }
}
