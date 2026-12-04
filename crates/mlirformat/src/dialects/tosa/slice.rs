#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.slice`: Slice operator.
///
/// Extracts a slice of input1, beginning at the start coordinates,
/// and extending for size elements in each direction.
/// No data conversion happens during a slice operation.
#[mlir::op("tosa.slice", format = "$input1 `,` $start `,` $size attr-dict `:` functional-type($input1 $start $size, $output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor, K::Any, K::Any], results = [K::Tensor]))]
pub struct SliceOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(start_ty)]
    pub start: ValueId,
    #[slot(size_ty)]
    pub size: ValueId,
    pub input1_ty: Type<'a>,
    #[dtype(strip = "tosa.shape")]
    pub start_ty: Type<'a>,
    #[dtype(strip = "tosa.shape")]
    pub size_ty: Type<'a>,
    pub output: Type<'a>,
}
