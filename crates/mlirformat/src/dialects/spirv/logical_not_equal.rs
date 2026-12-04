#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.LogicalNotEqual`: Result is true if Operand 1 and Operand 2 have different values. Result     is false if Operand 1 and Operand 2 have the same value.
///
/// Result Type must be a scalar or vector of Boolean type.
///
/// The type of Operand 1 must be the same as Result Type.
///
/// The type of Operand 2 must be the same as Result Type.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.LogicalNotEqual %0, %1 : i1
/// %2 = spirv.LogicalNotEqual %0, %1 : vector<4xi1>
/// ```
#[mlir::op("spirv.LogicalNotEqual", format = "$operand1 `,` $operand2 `:` type($operand1) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, SameOperandsAndResultShape, SameTypeOperands, UsableInSpecConstantOp), effects(), kinds(operands = [K::BoolLike, K::BoolLike], results = [K::BoolLike]))]
pub struct LogicalNotEqualOp<'a> {
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    #[slot(operand1_ty)]
    pub operand2: ValueId,
    pub operand1_ty: Type<'a>,
    #[dtype(i1 = operand1_ty)]
    pub result: Type<'a>,
}
