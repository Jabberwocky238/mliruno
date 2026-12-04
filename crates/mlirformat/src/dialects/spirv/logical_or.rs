#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.LogicalOr`: Result is true if either Operand 1 or Operand 2 is true. Result is false     if both Operand 1 and Operand 2 are false.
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
/// %2 = spirv.LogicalOr %0, %1 : i1
/// %2 = spirv.LogicalOr %0, %1 : vector<4xi1>
/// ```
#[mlir::op("spirv.LogicalOr", format = "$operand1 `,` $operand2 `:` type($operand1) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, SameOperandsAndResultShape, SameTypeOperands, UsableInSpecConstantOp), effects(), kinds(operands = [K::BoolLike, K::BoolLike], results = [K::BoolLike]))]
pub struct LogicalOrOp<'a> {
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    #[slot(operand1_ty)]
    pub operand2: ValueId,
    pub operand1_ty: Type<'a>,
    #[dtype(i1 = operand1_ty)]
    pub result: Type<'a>,
}
