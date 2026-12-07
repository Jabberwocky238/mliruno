//! affine 方言的 region 分支（MLIR `AffineOps.cpp` 里 `affine.for` / `affine.if` 的 `getSuccessorRegions`）

use alloc::vec;
use alloc::vec::Vec;
use core::ops::Range;

use mlircontext::{AffineExpr, AffineMap, Attribute, OpId};
use mlirformat::SsaCfg;
use mlirformat::dialects::affine;

use super::{BranchCx, Point, RegionBranch, RegionBranchTable, RegionTerminator, Successor};

pub(super) fn register(t: &mut RegionBranchTable) {
    t.add_op::<affine::ForOp>().add_op::<affine::IfOp>();
    t.add_terminator::<affine::YieldOp>();
}

/// 只有一个常量结果的界（MLIR `getConstantBound` 用到的 `isSingleConstant`）
fn single_constant(map: &Attribute<'_>) -> Option<i64> {
    match AffineMap::try_from(map).ok()?.results.as_slice() {
        [AffineExpr::Const(c)] => Some(*c),
        _ => None,
    }
}

/// 上下界都是常量时的迭代次数（MLIR `getTrivialConstantTripCount`）
fn trivial_trip_count(f: &affine::ForOp) -> Option<u64> {
    let (lb, ub) = (single_constant(&f.lower_bound_map)?, single_constant(&f.upper_bound_map)?);
    let step = f.step_value();
    if step <= 0 {
        return None;
    }
    Some(if ub <= lb { 0 } else { ((ub - lb) as u64).div_ceil(step as u64) })
}

impl<'a> RegionBranch<'a> for affine::ForOp {
    fn successors(&self, _: &BranchCx<'_, 'a>, _: OpId, from: Point) -> Vec<Successor> {
        let n = trivial_trip_count(self);
        match (from, n) {
            (Point::Parent, Some(0)) => vec![Successor::Parent],
            (Point::Parent, Some(_)) => vec![Successor::Region(0)],
            (Point::Terminator(_), Some(1)) => vec![Successor::Parent],
            _ => vec![Successor::Region(0), Successor::Parent],
        }
    }

    fn entry_operands(&self, _: Successor) -> Range<usize> {
        let at = self.lower_bound_operands.len() + self.upper_bound_operands.len();
        at..at + self.inits.len()
    }

    fn inputs(&self, ssa: &SsaCfg<'a>, op: OpId, to: Successor) -> Range<usize> {
        match to {
            Successor::Region(_) => 1..ssa.regions(op).first().and_then(|&r| ssa.blocks(r).first()).map_or(1, |&b| ssa.args(b).len()),
            Successor::Parent => 0..ssa.results(op).len(),
        }
    }

    fn inlinable(&self) -> bool {
        false
    }
}

impl<'a> RegionBranch<'a> for affine::IfOp {
    fn successors(&self, cx: &BranchCx<'_, 'a>, _: OpId, from: Point) -> Vec<Successor> {
        if let Point::Terminator(_) = from {
            return vec![Successor::Parent];
        }
        let else_empty = cx.ssa().blocks(self.else_region).is_empty();
        vec![Successor::Region(0), if else_empty { Successor::Parent } else { Successor::Region(1) }]
    }

    fn inputs(&self, ssa: &SsaCfg<'a>, op: OpId, to: Successor) -> Range<usize> {
        match to {
            Successor::Region(_) => 0..0,
            Successor::Parent => 0..ssa.results(op).len(),
        }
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
