#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.add`: Addition operation
///
/// With the `emitc.add` operation the arithmetic operator + (addition) can
/// be applied.
///
/// Example:
///
/// ```mlir
/// // Custom form of the addition operation.
/// %0 = emitc.add %arg0, %arg1 : (i32, i32) -> i32
/// %1 = emitc.add %arg2, %arg3 : (!emitc.ptr<f32>, i32) -> !emitc.ptr<f32>
/// ```
/// ```c++
/// // Code emitted for the operations above.
/// int32_t v5 = v1 + v2;
/// float* v6 = v3 + v4;
/// ```
#[mlir::op("emitc.add", format = "$lhs `,` $rhs attr-dict `:` functional-type($lhs $rhs, $result)", results(result))]
pub struct AddOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    pub lhs_ty: Type<'a>,
    pub rhs_ty: Type<'a>,
    pub result: Type<'a>,
}
