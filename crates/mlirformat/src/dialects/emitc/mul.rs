#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.mul`: Multiplication operation
///
/// With the `emitc.mul` operation the arithmetic operator * (multiplication) can
/// be applied.
///
/// Example:
///
/// ```mlir
/// // Custom form of the multiplication operation.
/// %0 = emitc.mul %arg0, %arg1 : (i32, i32) -> i32
/// %1 = emitc.mul %arg2, %arg3 : (f32, f32) -> f32
/// ```
/// ```c++
/// // Code emitted for the operations above.
/// int32_t v5 = v1 * v2;
/// float v6 = v3 * v4;
/// ```
#[mlir::op("emitc.mul", format = "$operand0 `,` $operand1 attr-dict `:` functional-type($operand0 $operand1, $result)", results(result))]
pub struct MulOp<'a> {
    #[slot(operand0_ty)]
    pub operand0: ValueId,
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    pub operand0_ty: Type<'a>,
    pub operand1_ty: Type<'a>,
    pub result: Type<'a>,
}
