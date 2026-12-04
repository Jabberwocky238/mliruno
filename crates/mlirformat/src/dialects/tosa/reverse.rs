#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.reverse`: Reverse operator.
///
/// Returns a tensor with the same type/values as the input, with the data
/// reversed along the given axis. No data conversion happens during a reverse
/// operation.
#[mlir::op("tosa.reverse", format = "$input1 attr-dict `:` functional-type($input1, $output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultElementType, SameOperandsAndResultRank, SameOperandsAndResultShape, TosaOp, TosaResolvableShapeOperands), effects(), ods("axis" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Tensor], results = [K::Tensor]))]
pub struct ReverseOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[attr(int = "i32")]
    pub axis: Attribute<'a>,
    pub input1_ty: Type<'a>,
    pub output: Type<'a>,
}
