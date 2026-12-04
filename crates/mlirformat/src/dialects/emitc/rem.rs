#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.rem`: Remainder operation
///
/// With the `emitc.rem` operation the arithmetic operator % (remainder) can
/// be applied.
///
/// Example:
///
/// ```mlir
/// // Custom form of the remainder operation.
/// %0 = emitc.rem %arg0, %arg1 : (i32, i32) -> i32
/// ```
/// ```c++
/// // Code emitted for the operation above.
/// int32_t v5 = v1 % v2;
/// ```
#[mlir::op("emitc.rem", format = "$operand0 `,` $operand1 attr-dict `:` functional-type($operand0 $operand1, $result)", results(result))]
pub struct RemOp<'a> {
    #[slot(operand0_ty)]
    pub operand0: ValueId,
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    pub operand0_ty: Type<'a>,
    pub operand1_ty: Type<'a>,
    pub result: Type<'a>,
}
