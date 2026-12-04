#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.unary_plus`: Unary plus operation
///
/// With the `emitc.unary_plus` operation the unary operator + (plus) can be
/// applied.
///
/// Example:
///
/// ```mlir
/// %0 = emitc.unary_plus %arg0 : (i32) -> i32
/// ```
/// ```c++
/// // Code emitted for the operation above.
/// int32_t v2 = +v1;
/// ```
#[mlir::op("emitc.unary_plus", format = "$operand attr-dict `:` functional-type($operand, $result)", results(result))]
pub struct UnaryPlusOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}
