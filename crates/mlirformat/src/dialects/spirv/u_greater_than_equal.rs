#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.UGreaterThanEqual`: Unsigned-integer comparison if Operand 1 is greater than or equal to     Operand 2.
///
/// Result Type must be a scalar or vector of Boolean type.
///
/// The type of Operand 1 and Operand 2  must be a scalar or vector of
/// integer type.  They must have the same component width, and they must
/// have the same number of components as Result Type.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %4 = spirv.UGreaterThanEqual %0, %1 : i32
/// %5 = spirv.UGreaterThanEqual %2, %3 : vector<4xi32>
/// ```
#[mlir::op("spirv.UGreaterThanEqual", format = "$operand1 `,` $operand2 `:` type($operand1) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultShape, SameTypeOperands, UnsignedOp, UsableInSpecConstantOp), effects(), kinds(results = [K::BoolLike]))]
pub struct UGreaterThanEqualOp<'a> {
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    #[slot(operand1_ty)]
    pub operand2: ValueId,
    pub operand1_ty: Type<'a>,
    #[dtype(i1 = operand1_ty)]
    pub result: Type<'a>,
}
