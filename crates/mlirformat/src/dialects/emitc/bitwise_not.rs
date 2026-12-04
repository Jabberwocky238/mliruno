#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.bitwise_not`: Bitwise not operation
///
/// With the `emitc.bitwise_not` operation the bitwise operator ~ (not) can
/// be applied.
///
/// Example:
///
/// ```mlir
/// %0 = emitc.bitwise_not %arg0 : (i32) -> i32
/// ```
/// ```c++
/// // Code emitted for the operation above.
/// int32_t v2 = ~v1;
/// ```
#[mlir::op("emitc.bitwise_not", format = "$operand attr-dict `:` functional-type($operand, $result)", results(result))]
pub struct BitwiseNotOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}
