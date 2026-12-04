#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ShiftRightArithmetic`: Shift the bits in Base right by the number of bits specified in Shift.     The most-significant bits are filled with the sign bit from Base.
///
/// Result Type must be a scalar or vector of integer type.
///
/// The type of each Base and Shift must be a scalar or vector of integer
/// type. Base and Shift must have the same number of components.  The
/// number of components and bit width of the type of Base must be the same
/// as in Result Type.
///
/// Shift is treated as unsigned. The result is undefined if Shift is
/// greater than or equal to the bit width of the components of Base.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.ShiftRightArithmetic %0, %1 : i32, i16
/// %5 = spirv.ShiftRightArithmetic %3, %4 : vector<3xi32>, vector<3xi16>
/// ```
#[mlir::op("spirv.ShiftRightArithmetic", format = "$operand1 `,` $operand2 attr-dict `:` type($operand1) `,` type($operand2)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultShape, UsableInSpecConstantOp), effects())]
pub struct ShiftRightArithmeticOp<'a> {
    #[slot(result)]
    pub operand1: ValueId,
    #[slot(operand2_ty)]
    pub operand2: ValueId,
    pub operand2_ty: Type<'a>,
    pub result: Type<'a>,
}
