#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.slice_shape`: Extract slice of a shape.
///
/// Extract a shape of size from input.
#[mlir::op("tosa.slice_shape", format = "$input `,` $start `,` $size attr-dict `:` functional-type($input $start $size, $output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, TosaOp, TosaResolvableShapeOperands, TosaShapeOperator), effects())]
pub struct SliceShapeOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(start_ty)]
    pub start: ValueId,
    #[slot(size_ty)]
    pub size: ValueId,
    #[dtype(strip = "tosa.shape")]
    pub input_ty: Type<'a>,
    pub start_ty: Type<'a>,
    pub size_ty: Type<'a>,
    #[dtype(strip = "tosa.shape")]
    pub output: Type<'a>,
}
