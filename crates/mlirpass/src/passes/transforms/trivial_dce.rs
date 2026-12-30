//! `TrivialDeadCodeElimination`（`trivial-dce`，同上游 `-trivial-dce`）：先删掉 op 内部各 region（含嵌套的）里从入口块
//! 走不到的块，再删掉所有 trivially dead 的 op（MLIR 的 `isOpTriviallyDead`）：不是终结符、结果都没人用，
//! 副作用已知且只有读、或分配自己的结果。副作用查注册表（[`MemEffects`]，op 声明的访存事实）。
//!
//! 删 op 用工作表算法：先把内部所有 op 放进表，删掉一个 op 后，它（及其内部 op）用到的、定义在它外面的值的定义 op
//! 重新入表，所以一条只供死代码使用的链一次就删干净。
//!
//! 选项同上游：`recursive`（缺省开）关掉时只看 op 直接的 region，不进嵌套 region；`remove-blocks`（缺省开）关掉时不删
//! 走不到的块。

use functable::Executor;
use mlircontext::{IdSet, OpId};
use mlircontext::StaticSingleAssignment;

use super::simplify_regions::erase_unreachable_blocks;
use crate::behaviors::MemEffects;
use crate::{Pass, PassCx, PassError};

/// 删除显然死的 op 与走不到的块
pub struct TrivialDeadCodeElimination {
    recursive: bool,
    remove_blocks: bool,
}

impl Default for TrivialDeadCodeElimination {
    fn default() -> Self {
        Self { recursive: true, remove_blocks: true }
    }
}

impl TrivialDeadCodeElimination {
    /// 登记了上游方言副作用的 trivial-dce
    pub fn new() -> Self {
        Self::default()
    }

    /// `recursive`：是否进嵌套 region
    pub fn recursive(mut self, on: bool) -> Self {
        self.recursive = on;
        self
    }

    /// `remove-blocks`：是否删走不到的块
    pub fn remove_blocks(mut self, on: bool) -> Self {
        self.remove_blocks = on;
        self
    }
}

impl<E: Executor + Sync> Pass<E> for TrivialDeadCodeElimination {
    fn name(&self) -> &str {
        "trivial-dce"
    }

    fn run(&self, (_, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        let regions = ssa.op(op).regions().to_vec();
        // 不递归时只看直接的 region：它们块里的 op 都不再往里走
        let direct = |ssa: &StaticSingleAssignment<'_>| -> Vec<OpId> {
            regions.iter().flat_map(|&r| ssa.region(r).blocks().to_vec()).flat_map(|b| ssa.block(b).ops().collect::<Vec<_>>()).collect()
        };
        if self.remove_blocks {
            let skip: IdSet<OpId> = if self.recursive { IdSet::default() } else { direct(ssa).into_iter().collect() };
            erase_unreachable_blocks(ssa, &regions, &skip);
        }
        // 先序收集后从尾部弹出：块内自下而上，使用者先于定义者被看到
        let mut work: Vec<OpId> = if self.recursive { ssa.op(op).preorder().skip(1).collect() } else { direct(ssa) };
        let in_scope = |ssa: &StaticSingleAssignment<'_>, d: OpId| self.recursive || ssa.op(d).parent_block().and_then(|b| ssa.block(b).parent()).is_some_and(|r| regions.contains(&r));
        while let Some(o) = work.pop() {
            if !ssa.op(o).exists() || !cx.dialects().trivially_dead(cx.ctx(), ssa, o) {
                continue;
            }
            let inner: Vec<OpId> = ssa.op(o).preorder().collect();
            let defs: Vec<OpId> = inner
                .iter()
                .flat_map(|&x| ssa.op(x).operands().iter().copied())
                .filter_map(|v| ssa.value(v).defining_op())
                .filter(|d| !inner.contains(d) && in_scope(ssa, *d))
                .collect();
            ssa.op_mut(o).erase();
            work.extend(defs);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::dialects::{arith, func, gpu};
    use mlirformat::{Dialect, Dialects};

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
        d.declare(&mut ctx);
        (ctx, d)
    }

    fn run(src: &str) -> String {
        let (ctx, ds) = setup();
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::on("func.func")
            .add(TrivialDeadCodeElimination::new())
            .run((&crate::test_exec(), PassCx::new(&ctx, &ds, &crate::Behaviors::upstream(&ds))), &mut ssa)
            .unwrap();
        ds.print((&crate::test_exec(), &ctx), &ssa, false)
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
