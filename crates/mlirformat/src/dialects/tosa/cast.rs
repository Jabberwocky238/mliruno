#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.cast`: Cast operation.
///
/// Casts a tensor from one data type to another.
#[mlir::op("tosa.cast", format = "$input attr-dict `:` functional-type($input, $output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultShape, TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor], results = [K::Tensor]))]
pub struct CastOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}
