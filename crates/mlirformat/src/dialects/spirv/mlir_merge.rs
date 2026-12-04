#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.mlir.merge`: A special terminator for merging a structured selection/loop.
///
/// We use `spirv.mlir.selection`/`spirv.mlir.loop` for modelling structured selection/loop.
/// This op is a terminator used inside their regions to mean jumping to the
/// merge point, which is the next op following the `spirv.mlir.selection` or
/// `spirv.mlir.loop` op. This op does not have a corresponding instruction in the
/// SPIR-V binary format; it's solely for structural purpose.
///
/// The instruction is also used to yield values from inside the selection/loop region
/// to the outside, as values that were sunk into the region cannot otherwise escape it.
#[mlir::op("spirv.mlir.merge", format = "attr-dict ($operands^ `:` type($operands))?", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [crate::dialects::spirv::SelectionOp, crate::dialects::spirv::LoopOp], IsTerminator, ReturnLike), effects())]
pub struct MergeOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}
