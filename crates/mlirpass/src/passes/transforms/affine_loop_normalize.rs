//! `AffineLoopNormalize`（`affine-loop-normalize`）：把 `affine.for` 规范成下界 0、步长 1（上游 `AffineLoopNormalize.cpp`
//! 与 `Utils.cpp` 的 `normalizeAffineFor`）。
//!
//! - 新上界 = `ceildiv(上界 - 下界, 步长)`（上界多结果时每个结果各减下界）；循环体开头放 `affine.apply` 把新归纳变量
//!   换回原值 `下界 + iv * 步长`。
//! - 下界多结果（`max`）的不动；已是下界 0、步长 1 的不动。
//! - `affine.parallel` 同样规范（上游 `normalizeAffineParallel`）；界里有 `max` / `min` 的不动。
//! - 选项 `promote-single-iter`：只迭代一次的循环先把循环体提到外面（上游 `promoteIfSingleIteration`）。

use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId, AttrTrait};
use mlirformat::{AffineExpr, AffineMap};
use mlirformat::dialects::affine;
use mlircontext::{At, StaticSingleAssignment};

use super::affine_loop_unroll::promote_if_single_iteration;
use crate::passes::affine_apply::MapComposer;
use crate::passes::conversions::Build;
use crate::{Behaviors, Pass, PassCx, PassError};

/// `affine-loop-normalize`
pub struct AffineLoopNormalize {
    behaviors: Behaviors,
    promote_single_iter: bool,
}

impl Default for AffineLoopNormalize {
    fn default() -> Self {
        Self::new()
    }
}

impl AffineLoopNormalize {
    pub fn new() -> Self {
        Self { behaviors: Behaviors::upstream(), promote_single_iter: false }
    }

    /// 选项 `promote-single-iter`
    pub fn promote_single_iter(mut self, on: bool) -> Self {
        self.promote_single_iter = on;
        self
    }

    /// 上游 `normalizeAffineFor`
    fn normalize(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, lp: OpId, f: affine::ForOp) {
        let ctx = cx.ctx();
        let step = f.step_value(ctx);
        let Some(lb) = AffineMap::of(f.lower_bound_map, ctx) else { return };
        let Some(ub) = AffineMap::of(f.upper_bound_map, ctx) else { return };
        if lb.single_constant() == Some(0) && step == 1 {
            return;
        }
        let [lb_expr] = &lb.results[..] else { return };
        let composer = MapComposer::new(cx.ctx(), cx.dialects(), ssa, &self.behaviors);
        // 新上界：(上界 - 下界) 上取整除以步长
        let padded = AffineMap { dims: lb.dims, syms: lb.syms, results: alloc::vec![lb_expr.clone(); ub.results.len()] };
        let (mut diff, mut ub_operands) = composer.difference((&ub, &f.upper_bound_operands), (&padded, &f.lower_bound_operands));
        composer.canonicalize(ctx, &mut diff, &mut ub_operands);
        let new_ub = AffineMap { dims: diff.dims, syms: diff.syms, results: diff.results.iter().map(|r| r.clone().ceil_div(AffineExpr::Const(step))).collect() }.simplified();
        // 原归纳变量 = 下界 - (-iv * 步长)
        let Some(&body) = ssa.region(f.region).blocks().first() else { return };
        let iv = ssa.block(body).args()[0];
        let scale = AffineMap { dims: 1, syms: 0, results: alloc::vec![AffineExpr::Dim(0).mul_const(step).neg()] };
        let (mut old_iv, mut old_iv_operands) = composer.difference((&lb, &f.lower_bound_operands), (&scale, &[iv]));
        composer.canonicalize(ctx, &mut old_iv, &mut old_iv_operands);
        let mut nf = f.clone();
        nf.upper_bound_map = new_ub.attr(ctx);
        nf.upper_bound_operands = ub_operands;
        nf.lower_bound_map = AffineMap::constant(0).attr(ctx);
        nf.lower_bound_operands = Vec::new();
        nf.step = ctx.attr(AttrData::int(1, Some(Ty::INDEX)));
        ssa.op_mut(lp).update(&nf).expect("同名同形的 affine.for");
        let uses: Vec<(OpId, usize)> = ssa.value(iv).uses().iter().map(|u| (u.op, u.index as usize)).collect();
        let apply = affine::ApplyOp { map: old_iv.attr(ctx), map_operands: old_iv_operands, result: Ty::INDEX, ..Default::default() };
        let new_iv: ValueId = Build::new(ssa, cx.dialects()).value(&apply, At::Start(body));
        for (o, i) in uses {
            ssa.op_mut(o).set_operand(i, new_iv);
        }
    }
}

impl AffineLoopNormalize {
    /// 上游 `normalizeAffineParallel`
    fn normalize_parallel(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, p: affine::ParallelOp) {
        let ctx = cx.ctx();
        let (lg, ug) = (p.lower_groups(ctx), p.upper_groups(ctx));
        if lg.iter().chain(&ug).any(|&g| g != 1) {
            return;
        }
        let steps = p.step_values(ctx);
        let Some(lb) = AffineMap::of(p.lower_bounds_map, ctx) else { return };
        let Some(ub) = AffineMap::of(p.upper_bounds_map, ctx) else { return };
        if steps.iter().zip(&lb.results).all(|(&s, e)| s == 1 && *e == AffineExpr::Const(0)) {
            return;
        }
        let nl = (lb.dims + lb.syms) as usize;
        let (lb_ops, ub_ops) = p.map_operands.split_at(nl);
        let composer = MapComposer::new(cx.ctx(), cx.dialects(), ssa, &self.behaviors);
        let (ranges, range_ops) = composer.difference((&ub, ub_ops), (&lb, lb_ops));
        let Some(&body) = ssa.region(p.region).blocks().first() else { return };
        let ivs = ssa.block(body).args().to_vec();
        let mut ub_exprs = Vec::new();
        // 倒着在块首插入，`affine.apply` 按维的次序排
        let mut applies = Vec::new();
        for (i, &step) in steps.iter().enumerate() {
            ub_exprs.push(ranges.results[i].clone().ceil_div(AffineExpr::Const(step)));
            let n = lb.dims;
            let map = AffineMap { dims: n + 1, syms: lb.syms, results: alloc::vec![lb.results[i].clone().add(AffineExpr::Dim(n).mul_const(step))] };
            let mut operands: Vec<ValueId> = lb_ops[..n as usize].to_vec();
            operands.push(ivs[i]);
            operands.extend_from_slice(&lb_ops[n as usize..]);
            applies.push((ivs[i], map, operands));
        }
        let mut np = p.clone();
        let dims = steps.len();
        np.set_steps(ctx, &alloc::vec![1; dims]);
        np.lower_bounds_map = (AffineMap { dims: 0, syms: 0, results: alloc::vec![AffineExpr::Const(0); dims] }).attr(ctx);
        np.upper_bounds_map = (AffineMap { dims: ranges.dims, syms: ranges.syms, results: ub_exprs }).attr(ctx);
        np.set_lower_groups(ctx, &alloc::vec![1; dims]);
        np.set_upper_groups(ctx, &alloc::vec![1; dims]);
        np.map_operands = range_ops;
        ssa.op_mut(op).update(&np).expect("同名同形的 affine.parallel");
        let mut at = At::Start(body);
        for (iv, map, operands) in applies {
            let uses: Vec<(OpId, usize)> = ssa.value(iv).uses().iter().map(|u| (u.op, u.index as usize)).collect();
            let apply = affine::ApplyOp { map: map.attr(ctx), map_operands: operands, result: Ty::INDEX, ..Default::default() };
            let v = Build::new(ssa, cx.dialects()).value(&apply, at);
            for (o, i) in uses {
                ssa.op_mut(o).set_operand(i, v);
            }
            at = At::After(ssa.value(v).defining_op().expect("apply 的结果"));
        }
    }
}

impl Pass for AffineLoopNormalize {
    fn name(&self) -> &str {
        "affine-loop-normalize"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        // 上游 walk 是后序：内层先
        for lp in ssa.op(root).postorder() {
            if let Some(p) = ssa.op(lp).get::<affine::ParallelOp>() {
                self.normalize_parallel(cx, ssa, lp, p);
                continue;
            }
            let Some(f) = ssa.op(lp).get::<affine::ForOp>() else { continue };
            if self.promote_single_iter && promote_if_single_iteration(cx, &self.behaviors, ssa, lp) {
                continue;
            }
            self.normalize(cx, ssa, lp, f);
        }
        Ok(())
    }
}
