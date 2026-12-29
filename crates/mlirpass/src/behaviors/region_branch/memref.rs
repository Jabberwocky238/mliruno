//! memref 方言的 region 分支（MLIR `MemRefOps.cpp` 里 `AllocaScopeOp::getSuccessorRegions`）

use core::ops::Range;
use smallvec::smallvec;

use mlircontext::OpId;
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::memref;

use super::{BranchCx, Point, RegionBranch, RegionTerminator, Successor, Successors};

impl<'a> RegionBranch<'a> for memref::AllocaScopeOp {
    fn successors(&self, _: &BranchCx<'_, 'a>, _: OpId, from: Point) -> Successors {
        match from {
            Point::Parent => smallvec![Successor::Region(0)],
            Point::Terminator(_) => smallvec![Successor::Parent],
        }
    }

    fn inputs(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, to: Successor) -> Range<usize> {
        match to {
            Successor::Region(_) => 0..0,
            Successor::Parent => 0..ssa.op(op).results().len(),
        }
    }

    /// 内联要看外层的自动分配作用域，交给 `AllocaScopeInliner`
    fn inlinable(&self) -> bool {
        false
    }
}

impl<'a> RegionTerminator<'a> for memref::AllocaScopeReturnOp {
    fn successor_operands(&self, _: Successor) -> Range<usize> {
        0..self.results.len()
    }
}
