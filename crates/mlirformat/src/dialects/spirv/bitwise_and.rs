#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.BitwiseAnd`: Result is 1 if both Operand 1 and Operand 2 are 1. Result is 0 if either     Operand 1 or Operand 2 are 0.
///
/// Results are computed per component, and within each component, per bit.
///
/// Result Type must be a scalar or vector of integer type.  The type of
/// Operand 1 and Operand 2  must be a scalar or vector of integer type.
/// They must have the same number of components as Result Type. They must
/// have the same component width as Result Type.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.BitwiseAnd %0, %1 : i32
/// %2 = spirv.BitwiseAnd %0, %1 : vector<4xi32>
/// ```
#[mlir::op("spirv.BitwiseAnd", format = "$operand1 `,` $operand2 attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, SameOperandsAndResultType, UsableInSpecConstantOp), effects())]
pub struct BitwiseAndOp<'a> {
    #[slot(result)]
    pub operand1: ValueId,
    #[slot(result)]
    pub operand2: ValueId,
    pub result: Type<'a>,
}
