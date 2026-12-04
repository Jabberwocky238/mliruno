#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.yield`: Acc yield and termination operation
///
/// `acc.yield` is a special terminator operation for block inside regions in
/// various acc ops (including parallel, loop, atomic.update). It returns values
/// to the immediately enclosing acc op.
#[mlir::op("acc.yield", format = "attr-dict ($operands^ `:` type($operands))?", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [FirstprivateRecipeOp, LoopOp, ParallelOp, PrivateRecipeOp, ReductionRecipeOp, ReductionInitOp, ReductionCombineRegionOp, SerialOp, AtomicUpdateOp, crate::dialects::acc::ComputeRegionOp], IsTerminator, ReturnLike), effects())]
pub struct YieldOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}
