//! `Dce`：删掉 op 内部所有 trivially dead 的 op（MLIR 的 `isOpTriviallyDead`）：不是终结符、结果都没人用，
//! 副作用已知且只有读、或分配自己的结果。副作用查 pass 自己保存的 [`EffectsTable`]，外部扩展往里登记更多 op。
//!
//! 工作表算法：先把内部所有 op 放进表，删掉一个 op 后，它（及其内部 op）用到的、定义在它外面的值的定义 op
//! 重新入表，所以一条只供死代码使用的链一次就删干净。

use mlircontext::{Context, OpId, Traits};
use mlirformat::SsaCfg;

use crate::{EffectKind, EffectsTable, Exec, Pass, PassCx, PassError};

/// 删除死代码
pub struct Dce {
    effects: EffectsTable,
}

impl Default for Dce {
    fn default() -> Self {
        Self { effects: EffectsTable::upstream() }
    }
}

impl Dce {
    /// 登记了上游方言副作用的 DCE
    pub fn new() -> Self {
        Self::default()
    }

    /// 副作用表：外部扩展在这里登记自己的 op
    pub fn effects_mut(&mut self) -> &mut EffectsTable {
        &mut self.effects
    }

    /// `op` 删掉也不影响程序
    fn trivially_dead(&self, ctx: &Context, ssa: &SsaCfg<'_>, op: OpId) -> bool {
        if ctx.has_trait(ssa.op(op), Traits::IS_TERMINATOR) || ssa.results(op).iter().any(|&v| ssa.has_uses(v)) {
            return false;
        }
        let Some(effects) = self.effects.of(ctx, ssa, op) else { return false };
        effects.iter().all(|e| match e.kind {
            EffectKind::Read => true,
            EffectKind::Alloc => e.on.is_some_and(|v| ssa.defining_op(v) == Some(op)),
            EffectKind::Write | EffectKind::Free => false,
        })
    }
}

impl Pass for Dce {
    fn name(&self) -> &str {
        "dce"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        // 先序收集后从尾部弹出：块内自下而上，使用者先于定义者被看到
        let mut work: Vec<OpId> = ssa.preorder(op).skip(1).collect();
        while let Some(o) = work.pop() {
            if !ssa.contains(o) || !self.trivially_dead(cx.ctx(), ssa, o) {
                continue;
            }
            let inner: Vec<OpId> = ssa.preorder(o).collect();
            let defs: Vec<OpId> = inner
                .iter()
                .flat_map(|&x| ssa.operands(x).iter().copied())
                .filter_map(|v| ssa.defining_op(v))
                .filter(|d| !inner.contains(d))
                .collect();
            ssa.erase(o);
            work.extend(defs);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::dialects::{arith, func, gpu};
    use mlirformat::{Dialect, Dialects, parse, print};
    use moremath::ThreadSingle;

    use super::*;
    use crate::PassManager;

    fn setup() -> (Context, Dialects) {
        let mut f = func::FuncDialect::default();
        f.register_op::<func::FuncOp>();
        f.register_op::<func::Return>();
        f.register_op::<func::Call>();
        let mut a = arith::ArithDialect::default();
        a.register_op::<arith::Constant>();
        a.register_op::<arith::AddI>();
        a.register_op::<arith::MulI>();
        let mut g = gpu::GpuDialect::default();
        g.register_op::<gpu::AllocOp>();
        g.register_op::<gpu::DeallocOp>();
        let mut d = Dialects::new();
        d.add(f);
        d.add(a);
        d.add(g);
        let mut ctx = Context::new();
        d.declare_traits(&mut ctx);
        (ctx, d)
    }

    fn run(src: &str) -> String {
        let (ctx, ds) = setup();
        let mut ssa = parse(&ds, &ctx, src).unwrap();
        PassManager::on("func.func").add(Dce::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &ThreadSingle).unwrap();
        print(&ds, &ctx, &ssa, false)
    }

    /// 只供死代码使用的整条链一次删掉；被使用的、终结符留下
    #[test]
    fn removes_dead_chains() {
        let src = "func.func @f(%arg0: i32) -> i32 {
  %c1_i32 = arith.constant 1 : i32
  %c2_i32 = arith.constant 2 : i32
  %0 = arith.addi %arg0, %c2_i32 : i32
  %1 = arith.muli %0, %0 : i32
  %2 = arith.addi %arg0, %c1_i32 : i32
  return %2 : i32
}
";
        let want = "func.func @f(%arg0: i32) -> i32 {
  %c1_i32 = arith.constant 1 : i32
  %0 = arith.addi %arg0, %c1_i32 : i32
  return %0 : i32
}
";
        assert_eq!(run(src), want);
    }

    /// 有副作用（没有 NoMemoryEffect）的 op 即使结果没人用也保留
    #[test]
    fn keeps_side_effects() {
        let src = "func.func @g() -> i32
func.func @f() {
  %0 = call @g() : () -> i32
  return
}
";
        assert_eq!(run(src), src);
    }

    /// 副作用查表：没人用的分配可以删；释放是写，保留（连带它用到的分配）
    #[test]
    fn uses_effects_table() {
        let src = "func.func @f() {
  %0 = gpu.alloc () : memref<4xf32>
  %1 = gpu.alloc () : memref<8xf32>
  gpu.dealloc %1 : memref<8xf32>
  return
}
";
        let want = "func.func @f() {
  %memref = gpu.alloc  () : memref<8xf32>
  gpu.dealloc  %memref : memref<8xf32>
  return
}
";
        assert_eq!(run(src), want);
    }
}
