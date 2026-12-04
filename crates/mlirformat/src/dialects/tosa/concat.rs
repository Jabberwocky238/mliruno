#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.concat`: Concatenates tensors along one dimension.
///
/// Concatenate a list of tensors along a given axis.
/// No data conversion happens during a concat operation.
#[mlir::op("tosa.concat", format = "$input1 attr-dict `:` functional-type($input1, $output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, TosaOp, TosaResolvableShapeOperands), effects(), ods("axis" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(results = [K::Tensor]))]
pub struct ConcatOp<'a> {
    #[slot(input1_ty)]
    pub input1: Vec<ValueId>,
    #[attr(int = "i32")]
    pub axis: Attribute<'a>,
    pub input1_ty: Vec<Type<'a>>,
    pub output: Type<'a>,
}
