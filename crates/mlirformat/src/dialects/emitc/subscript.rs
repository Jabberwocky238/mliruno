#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.subscript`: Subscript operation
///
/// With the `emitc.subscript` operation the subscript operator `[]` can be applied
/// to variables or arguments of array, pointer and opaque type.
///
/// Example:
///
/// ```mlir
/// %i = index.constant 1
/// %j = index.constant 7
/// %0 = emitc.subscript %arg0[%i, %j] : (!emitc.array<4x8xf32>, index, index)
///        -> !emitc.lvalue<f32>
/// %1 = emitc.subscript %arg1[%i] : (!emitc.ptr<i32>, index)
///        -> !emitc.lvalue<i32>
/// ```
#[mlir::op("emitc.subscript", format = "$value `[` $indices `]` attr-dict `:` functional-type($value $indices, $result)", results(result))]
pub struct SubscriptOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub value_ty: Type<'a>,
    pub indices_ty: Vec<Type<'a>>,
    #[dtype(strip = "emitc.lvalue")]
    pub result: Type<'a>,
}
