#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.LogicalNot`: Result is true if Operand is false.  Result is false if Operand is true.
///
/// Result Type must be a scalar or vector of Boolean type.
///
/// The type of Operand must be the same as Result Type.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.LogicalNot %0 : i1
/// %2 = spirv.LogicalNot %0 : vector<4xi1>
/// ```
#[mlir::op("spirv.LogicalNot", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultShape, SameTypeOperands, UsableInSpecConstantOp), effects(), kinds(operands = [K::BoolLike], results = [K::BoolLike]))]
pub struct LogicalNotOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    #[dtype(i1 = operand_ty)]
    pub result: Type<'a>,
}
