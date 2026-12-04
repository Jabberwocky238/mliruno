#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.div`: Division operation
///
/// With the `emitc.div` operation the arithmetic operator / (division) can
/// be applied.
///
/// Example:
///
/// ```mlir
/// // Custom form of the division operation.
/// %0 = emitc.div %arg0, %arg1 : (i32, i32) -> i32
/// %1 = emitc.div %arg2, %arg3 : (f32, f32) -> f32
/// ```
/// ```c++
/// // Code emitted for the operations above.
/// int32_t v5 = v1 / v2;
/// float v6 = v3 / v4;
/// ```
#[mlir::op("emitc.div", format = "$operand0 `,` $operand1 attr-dict `:` functional-type($operand0 $operand1, $result)", results(result))]
pub struct DivOp<'a> {
    #[slot(operand0_ty)]
    pub operand0: ValueId,
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    pub operand0_ty: Type<'a>,
    pub operand1_ty: Type<'a>,
    pub result: Type<'a>,
}
