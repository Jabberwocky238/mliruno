#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Ordered`: Result is true if both x == x and y == y are true, where IEEE comparison     is used, otherwise result is false.
///
/// Result Type must be a scalar or vector of Boolean type.
///
/// x must be a scalar or vector of floating-point type.  It must have the
/// same number of components as Result Type.
///
/// y must have the same type as x.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %4 = spirv.Ordered %0, %1 : f32
/// %5 = spirv.Ordered %2, %3 : vector<4xf32>
/// ```
#[mlir::op("spirv.Ordered", format = "$operand1 `,` $operand2 `:` type($operand1) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, SameOperandsAndResultShape, SameTypeOperands), effects(), kinds(results = [K::BoolLike]))]
pub struct OrderedOp<'a> {
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    #[slot(operand1_ty)]
    pub operand2: ValueId,
    pub operand1_ty: Type<'a>,
    #[dtype(i1 = operand1_ty)]
    pub result: Type<'a>,
}
