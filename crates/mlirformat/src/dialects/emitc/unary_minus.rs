#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.unary_minus`: Unary minus operation
///
/// With the `emitc.unary_minus` operation the unary operator - (minus) can be
/// applied.
///
/// Example:
///
/// ```mlir
/// %0 = emitc.unary_minus %arg0 : (i32) -> i32
/// ```
/// ```c++
/// // Code emitted for the operation above.
/// int32_t v2 = -v1;
/// ```
#[mlir::op("emitc.unary_minus", format = "$operand attr-dict `:` functional-type($operand, $result)", results(result))]
pub struct UnaryMinusOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}
