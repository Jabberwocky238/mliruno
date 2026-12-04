#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.concat_shape`: Concatenates a list of shapes.
///
/// Concatenates a list of shapes into a new shape with length equal to the sum
/// of the lengths of the inputs.
#[mlir::op("tosa.concat_shape", format = "$input attr-dict `:` functional-type($input, $output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, TosaOp, TosaResolvableShapeOperands, TosaShapeOperator), effects())]
pub struct ConcatShapeOp<'a> {
    #[slot(input_ty)]
    pub input: Vec<ValueId>,
    pub input_ty: Vec<Type<'a>>,
    #[dtype(strip = "tosa.shape")]
    pub output: Type<'a>,
}
