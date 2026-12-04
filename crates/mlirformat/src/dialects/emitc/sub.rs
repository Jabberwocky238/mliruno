#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.sub`: Subtraction operation
///
/// With the `emitc.sub` operation the arithmetic operator - (subtraction) can
/// be applied.
///
/// Example:
///
/// ```mlir
/// // Custom form of the substraction operation.
/// %0 = emitc.sub %arg0, %arg1 : (i32, i32) -> i32
/// %1 = emitc.sub %arg2, %arg3 : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
/// %2 = emitc.sub %arg4, %arg5 : (!emitc.ptr<i32>, !emitc.ptr<i32>)
///     -> !emitc.ptrdiff_t
/// ```
/// ```c++
/// // Code emitted for the operations above.
/// int32_t v7 = v1 - v2;
/// float* v8 = v3 - v4;
/// ptrdiff_t v9 = v5 - v6;
/// ```
#[mlir::op("emitc.sub", format = "$lhs `,` $rhs attr-dict `:` functional-type($lhs $rhs, $result)", results(result))]
pub struct SubOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    pub lhs_ty: Type<'a>,
    pub rhs_ty: Type<'a>,
    pub result: Type<'a>,
}
