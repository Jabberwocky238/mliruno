//! affine 方言的 region 分支（MLIR `AffineOps.cpp` 里 `affine.for` / `affine.if` 的 `getSuccessorRegions`）

use smallvec::smallvec;
use core::ops::Range;

use mlircontext::{Attr, AttrData, OpId, Context, AttrTrait};
use mlirformat::{AffineExpr, AffineMap};
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::affine;

use super::{BranchCx, Point, RegionBranch, RegionTerminator, Successor, Successors};

/// 只有一个常量结果的界（MLIR `getConstantBound` 用到的 `isSingleConstant`）
fn single_constant(ctx: &Context, map: Attr) -> Option<i64> {
    match AffineMap::of(map, ctx)?.results.as_slice() {
        [AffineExpr::Const(c)] => Some(*c),
        _ => None}
}

/// 上下界都是常量时的迭代次数（MLIR `getTrivialConstantTripCount`）
fn trivial_trip_count(ctx: &Context, f: &affine::ForOp) -> Option<u64> {
    let (lb, ub) = (single_constant(ctx, f.lower_bound_map)?, single_constant(ctx, f.upper_bound_map)?);
    let step = f.step_value(ctx);
    if step <= 0 {
        return None;
    }
    Some(if ub <= lb { 0 } else { ((ub - lb) as u64).div_ceil(step as u64) })
}

impl<'a> RegionBranch<'a> for affine::ForOp {
    fn successors(&self, _: &BranchCx<'_, 'a>, _: OpId, from: Point) -> Successors {
        let ctx = _.ssa().ctx();
        let n = trivial_trip_count(ctx, self);
        match (from, n) {
            (Point::Parent, Some(0)) => smallvec![Successor::Parent],
            (Point::Parent, Some(_)) => smallvec![Successor::Region(0)],
            (Point::Terminator(_), Some(1)) => smallvec![Successor::Parent],
            _ => smallvec![Successor::Region(0), Successor::Parent]}
    }

    fn entry_operands(&self, _: Successor) -> Range<usize> {
        let at = self.lower_bound_operands.len() + self.upper_bound_operands.len();
        at..at + self.inits.len()
    }

    fn inputs(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, to: Successor) -> Range<usize> {
        match to {
            Successor::Region(_) => 1..ssa.op(op).regions().first().and_then(|&r| ssa.region(r).blocks().first()).map_or(1, |&b| ssa.block(b).args().len()),
            Successor::Parent => 0..ssa.op(op).results().len()}
    }

    fn inlinable(&self) -> bool {
        false
    }
}

impl<'a> RegionBranch<'a> for affine::IfOp {
    fn successors(&self, cx: &BranchCx<'_, 'a>, _: OpId, from: Point) -> Successors {
        if let Point::Terminator(_) = from {
            return smallvec![Successor::Parent];
        }
        let else_empty = cx.ssa().region(self.else_region).blocks().is_empty();
        smallvec![Successor::Region(0), if else_empty { Successor::Parent } else { Successor::Region(1) }]
    }

    fn inputs(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, to: Successor) -> Range<usize> {
        match to {
            Successor::Region(_) => 0..0,
            Successor::Parent => 0..ssa.op(op).results().len()}
    }

    fn inlinable(&self) -> bool {
        false
    }
}

impl<'a> RegionTerminator<'a> for affine::YieldOp {
    fn successor_operands(&self, _: Successor) -> Range<usize> {
        0..self.operands.len()
    }
}
