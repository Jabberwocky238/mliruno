#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.IsNormal`: Result is true if x is an IEEE normal number, otherwise result is false
///
/// Result Type must be a scalar or vector of Boolean type.
///
/// x must be a scalar or vector of floating-point type.  It must have the
/// same number of components as Result Type.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.IsNormal %0: f32
/// %3 = spirv.IsNormal %1: vector<4xf32>
/// ```
#[mlir::op("spirv.IsNormal", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultShape, SameTypeOperands), effects(), kinds(results = [K::BoolLike]))]
pub struct IsNormalOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    #[dtype(i1 = operand_ty)]
    pub result: Type<'a>,
}
