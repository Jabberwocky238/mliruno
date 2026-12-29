//! nvvm 方言读特殊寄存器的 op 的整数范围（MLIR `nvvmInferResultRanges`）：有 `range` 属性时取 `[lower, upper]`
//! （同上游，上界也算在内），没有时取整个类型的范围。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData};
use mlirformat::ApInt;
use StaticSingleAssignment;
use mlirformat::dialects::llvm::LlvmAttr;
use mlirformat::dialects::nvvm;

use super::{ConstantIntRanges, Handler, InferIntRange, Table};

pub(super) fn register(t: &mut Table<dyn Handler>) {
    t.add::<nvvm::BlockInClusterIdXOp>();
    t.add::<nvvm::BlockInClusterIdYOp>();
    t.add::<nvvm::BlockInClusterIdZOp>();
    t.add::<nvvm::ClusterIdOp>();
    t.add::<nvvm::ClusterDimBlocksXOp>();
    t.add::<nvvm::ClusterDimBlocksYOp>();
    t.add::<nvvm::ClusterDimBlocksZOp>();
    t.add::<nvvm::ClusterDimOp>();
    t.add::<nvvm::ClusterIdXOp>();
    t.add::<nvvm::ClusterIdYOp>();
    t.add::<nvvm::ClusterIdZOp>();
    t.add::<nvvm::BlockIdXOp>();
    t.add::<nvvm::BlockIdYOp>();
    t.add::<nvvm::BlockIdZOp>();
    t.add::<nvvm::GridIdOp>();
    t.add::<nvvm::LaneIdOp>();
    t.add::<nvvm::ClusterDimXOp>();
    t.add::<nvvm::ClusterDimYOp>();
    t.add::<nvvm::ClusterDimZOp>();
    t.add::<nvvm::GridDimXOp>();
    t.add::<nvvm::GridDimYOp>();
    t.add::<nvvm::GridDimZOp>();
    t.add::<nvvm::SmDimOp>();
    t.add::<nvvm::BlockDimXOp>();
    t.add::<nvvm::BlockDimYOp>();
    t.add::<nvvm::BlockDimZOp>();
    t.add::<nvvm::WarpDimOp>();
    t.add::<nvvm::SmIdOp>();
    t.add::<nvvm::ThreadIdXOp>();
    t.add::<nvvm::ThreadIdYOp>();
    t.add::<nvvm::ThreadIdZOp>();
    t.add::<nvvm::WarpIdOp>();
    t.add::<nvvm::WarpSizeOp>();
}

/// `range` 属性（`<iN, lower, upper>`）给出的范围
fn of_range(range: Option<Attr>, res: Ty) -> Option<ConstantIntRanges> {
    let w = ConstantIntRanges::storage_width(res);
    if w == 0 {
        return None;
    }
    let Some(a) = range else { return Some(ConstantIntRanges::max_range(w)) };
    let (lo, hi) = a.llvm_constant_range()?;
    let (lo, hi) = (ApInt::new(w, lo), ApInt::new(w, hi));
    Some(ConstantIntRanges { umin: lo, umax: hi, smin: lo, smax: hi })
}

impl<'a> InferIntRange<'a> for nvvm::BlockInClusterIdXOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::BlockInClusterIdYOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::BlockInClusterIdZOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::ClusterIdOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::ClusterDimBlocksXOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::ClusterDimBlocksYOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::ClusterDimBlocksZOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::ClusterDimOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::ClusterIdXOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::ClusterIdYOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::ClusterIdZOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::BlockIdXOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::BlockIdYOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::BlockIdZOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::GridIdOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::LaneIdOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::ClusterDimXOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::ClusterDimYOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::ClusterDimZOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::GridDimXOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::GridDimYOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::GridDimZOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::SmDimOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::BlockDimXOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::BlockDimYOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::BlockDimZOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::WarpDimOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::SmIdOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::ThreadIdXOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::ThreadIdYOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::ThreadIdZOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::WarpIdOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}

impl<'a> InferIntRange<'a> for nvvm::WarpSizeOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![of_range(self.range.as_ref(), ssa.cfg().interners().legacy_type(self.res))]
    }
}
