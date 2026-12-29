//! 没有 `shared_outs` 的 `scf.forall` 改写成顺序或并行循环（MLIR `ForallToFor.cpp`、`ForallToParallel.cpp`）：
//!
//! - `ForallToForLoop`（`-scf-forall-to-for`）：每一维一层 `scf.for`，循环体搬进最内层；带 `shared_outs` 的跳过（上游只警告）。
//! - `ForallToParallelLoop`（`-scf-forall-to-parallel`）：一个 `scf.parallel`，终结符换成 `scf.reduce`，`mapping` 带到属性里；
//!   带 `shared_outs` 的报错。
//!
//! - `ParallelForToNestedFors`（`-scf-parallel-for-to-nested-fors`）：没有结果的 `scf.parallel` 同样改成嵌套 `scf.for`。
//!
//! 静态的下界、上界、步长先依次建成 `arith.constant`（上游 `getLowerBound` / `getUpperBound` / `getStep`）。

use mlirformat::Const;
use crate::consts::CtxBuild;
use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, Sym, OpId, Ty, ValueId};
use mlirformat::dialects::{arith, scf};
use mlircontext::{At, StaticSingleAssignment};

use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// `scf.forall` → 嵌套 `scf.for`
pub struct ForallToForLoop {
    behaviors: Behaviors,
}

/// `scf.forall` → `scf.parallel`
pub struct ForallToParallelLoop {
    behaviors: Behaviors,
}

/// 没有结果的 `scf.parallel` → 嵌套 `scf.for`
pub struct ParallelForToNestedFors {
    behaviors: Behaviors,
}

impl Default for ParallelForToNestedFors {
    fn default() -> Self {
        Self::new()
    }
}

impl ParallelForToNestedFors {
    pub fn new() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl Pass for ParallelForToNestedFors {
    fn name(&self) -> &str {
        "scf-parallel-for-to-nested-fors"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let work: Vec<OpId> = ssa.op(root).postorder().into_iter().filter(|&o| ssa.op(o).is::<scf::ParallelOp>()).collect();
        for op in work {
            let Some(p) = ssa.op(op).get::<scf::ParallelOp>() else { continue };
            // 有结果的不支持（上游只记调试信息、跳过）
            if !p.results.is_empty() {
                continue;
            }
            let Some(&body) = ssa.region(p.region).blocks().first() else { continue };
            let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
            Lowering { rw: &mut rw, op }.nest(&p.lower_bound, &p.upper_bound, &p.step, body);
        }
        Ok(())
    }
}

impl Default for ForallToForLoop {
    fn default() -> Self {
        Self::new()
    }
}

impl ForallToForLoop {
    pub fn new() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl Default for ForallToParallelLoop {
    fn default() -> Self {
        Self::new()
    }
}

impl ForallToParallelLoop {
    pub fn new() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl Pass for ForallToForLoop {
    fn name(&self) -> &str {
        "scf-forall-to-for"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let work: Vec<OpId> = ssa.op(root).postorder().into_iter().filter(|&o| ssa.op(o).is::<scf::ForallOp>()).collect();
        for op in work {
            let Some(f) = ssa.op(op).get::<scf::ForallOp>() else { continue };
            if !f.outputs.is_empty() {
                continue;
            }
            let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
            Lowering { rw: &mut rw, op }.to_for(&f);
        }
        Ok(())
    }
}

impl Pass for ForallToParallelLoop {
    fn name(&self) -> &str {
        "scf-forall-to-parallel"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let work: Vec<OpId> = ssa.op(root).postorder().into_iter().filter(|&o| ssa.op(o).is::<scf::ForallOp>()).collect();
        for op in work {
            let Some(f) = ssa.op(op).get::<scf::ForallOp>() else { continue };
            if !f.outputs.is_empty() {
                return Err(PassError::new(self.name(), "only fully bufferized scf.forall ops can be lowered to scf.parallel").at(op));
            }
            let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
            Lowering { rw: &mut rw, op }.to_parallel(&f);
        }
        Ok(())
    }
}

/// 改写一个 `scf.forall`
struct Lowering<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    op: OpId,
}

impl Lowering<'_, '_, '_> {
    /// 静态与动态合成一列值：静态的在 forall 前建 `arith.constant`（上游 `getValueOrCreateConstantIndexOp`）
    fn values(&mut self, stat: Attr, dynamic: &[ValueId]) -> Vec<ValueId> {
        let ctx = self.rw.ctx();
        let mut d = dynamic.iter();
        let mut out = Vec::new();
        for x in Const::ints_of(ctx, stat).unwrap_or_default() {
            if x == i64::MIN {
                out.extend(d.next().copied());
            } else {
                out.push(self.rw.create_value(&arith::Constant { value: ctx.integer(i128::from(x), Ty::INDEX), result: Ty::INDEX, ..Default::default() }, self.op));
            }
        }
        out
    }

    fn bounds(&mut self, f: &scf::ForallOp) -> (Vec<ValueId>, Vec<ValueId>, Vec<ValueId>) {
        let lbs = self.values(f.static_lower_bound, &f.dynamic_lower_bound);
        let ubs = self.values(f.static_upper_bound, &f.dynamic_upper_bound);
        let steps = self.values(f.static_step, &f.dynamic_step);
        (lbs, ubs, steps)
    }

    /// forall 的循环体块
    fn body(&self, f: &scf::ForallOp) -> Option<mlircontext::BlockId> {
        self.rw.ssa().region(f.region).blocks().first().copied()
    }

    fn to_for(&mut self, f: &scf::ForallOp) {
        let Some(body) = self.body(f) else { return };
        let (lbs, ubs, steps) = self.bounds(f);
        self.nest(&lbs, &ubs, &steps, body);
    }

    /// 嵌套 `scf.for` 取代 op，`body`（去掉终结符）搬进最内层，块参数换成各层归纳变量
    fn nest(&mut self, lbs: &[ValueId], ubs: &[ValueId], steps: &[ValueId], body: mlircontext::BlockId) {
        // 上游 `buildLoopNest`：外层在 forall 处，内层建在外层循环体开头
        let mut at = At::Before(self.op);
        let mut ivs = Vec::new();
        let mut innermost_yield = None;
        for ((&lb, &ub), &step) in lbs.iter().zip(ubs).zip(steps) {
            let l = self.rw.create_at(&scf::For { lower_bound: lb, upper_bound: ub, step, ..Default::default() }, at);
            let region = self.rw.ssa().op(l).regions()[0];
            let b = self.rw.add_block(region);
            ivs.push(self.rw.add_arg(b, mlircontext::Ty::INDEX));
            let y = self.rw.create_at(&scf::YieldOp::default(), At::End(b));
            innermost_yield = Some(y);
            at = At::Before(y);
        }
        let Some(y) = innermost_yield else { return };
        if let Some(t) = self.rw.ssa().block(body).last_op() {
            self.rw.erase(t);
        }
        self.rw.inline_block_before(body, y, &ivs);
        self.rw.erase(self.op);
    }

    fn to_parallel(&mut self, f: &scf::ForallOp) {
        let ctx = self.rw.ctx();
        let Some(body) = self.body(f) else { return };
        let (lbs, ubs, steps) = self.bounds(f);
        let mut attrs = Vec::new();
        if let Some(m) = &f.mapping {
            attrs.push((ctx.sym("mapping"), m.clone()));
        }
        let p = self.rw.create(&scf::ParallelOp { lower_bound: lbs, upper_bound: ubs, step: steps, attrs, ..Default::default() }, self.op);
        if let Some(t) = self.rw.ssa().block(body).last_op() {
            self.rw.erase(t);
        }
        self.rw.create_at(&scf::ReduceOp::default(), At::End(body));
        let region = self.rw.ssa().op(p).regions()[0];
        self.rw.inline_region(f.region, region);
        self.rw.erase(self.op);
    }
}
