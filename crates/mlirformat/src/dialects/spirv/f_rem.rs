#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.FRem`: The floating-point remainder whose sign matches the sign of Operand 1.
///
/// Result Type must be a scalar or vector of floating-point type.
///
/// The types of Operand 1 and Operand 2 both must be the same as Result
/// Type.
///
/// Results are computed per component.  The resulting value is undefined
/// if Operand 2 is 0.  Otherwise, the result is the remainder r of Operand
/// 1 divided by Operand 2 where if r ≠ 0, the sign of r is the same as the
/// sign of Operand 1.
///
/// #### Example:
///
/// ```mlir
/// %4 = spirv.FRem %0, %1 : f32
/// %5 = spirv.FRem %2, %3 : vector<4xf32>
/// ```
#[mlir::op("spirv.FRem", format = "$operand1 `,` $operand2 attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct FRemOp<'a> {
    #[slot(result)]
    pub operand1: ValueId,
    #[slot(result)]
    pub operand2: ValueId,
    pub result: Type<'a>,
}
