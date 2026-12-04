#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.bitwise_left_shift`: Bitwise left shift operation
///
/// With the `emitc.bitwise_left_shift` operation the bitwise operator <<
/// (left shift) can be applied.
///
/// Example:
///
/// ```mlir
/// %0 = emitc.bitwise_left_shift %arg0, %arg1 : (i32, i32) -> i32
/// ```
/// ```c++
/// // Code emitted for the operation above.
/// int32_t v3 = v1 << v2;
/// ```
#[mlir::op("emitc.bitwise_left_shift", format = "$lhs `,` $rhs attr-dict `:` functional-type($lhs $rhs, $result)", results(result))]
pub struct BitwiseLeftShiftOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    pub lhs_ty: Type<'a>,
    pub rhs_ty: Type<'a>,
    pub result: Type<'a>,
}
