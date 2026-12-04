#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.SRem`: Signed remainder operation for the remainder whose sign matches the sign     of Operand 1.
///
/// Result Type must be a scalar or vector of integer type.
///
/// The type of Operand 1 and Operand 2  must be a scalar or vector of
/// integer type.  They must have the same number of components as Result
/// Type. They must have the same component width as Result Type.
///
/// Results are computed per component.  The resulting value is undefined
/// if Operand 2 is 0.  Otherwise, the result is the remainder r of Operand
/// 1 divided by Operand 2 where if r ≠ 0, the sign of r is the same as the
/// sign of Operand 1.
///
/// #### Example:
///
/// ```mlir
/// %4 = spirv.SRem %0, %1 : i32
/// %5 = spirv.SRem %2, %3 : vector<4xi32>
///
/// ```
#[mlir::op("spirv.SRem", format = "$operand1 `,` $operand2 attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, UsableInSpecConstantOp), effects())]
pub struct SRemOp<'a> {
    #[slot(result)]
    pub operand1: ValueId,
    #[slot(result)]
    pub operand2: ValueId,
    pub result: Type<'a>,
}
