#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.array.broadcast`: construct an array with the given value stored at every index
///
/// This operation represents a broadcast of the 'value' operand to all indices
/// of the array. It is equivalent to
/// ```text
/// %0 = smt.declare_fun "array" : !smt.array<[!smt.int -> !smt.bool]>
/// %1 = smt.forall ["idx"] {
/// ^bb0(%idx: !smt.int):
///   %2 = smt.array.select %0[%idx] : !smt.array<[!smt.int -> !smt.bool]>
///   %3 = smt.eq %value, %2 : !smt.bool
///   smt.yield %3 : !smt.bool
/// }
/// smt.assert %1
/// // return %0
/// ```
///
/// In SMT-LIB, this is frequently written as
/// `((as const (Array Int Bool)) value)`.
#[mlir::op("smt.array.broadcast", format = "$value attr-dict `:` qualified(type($result))", results(result))]
pub struct ArrayBroadcastOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[dtype(el = result)]
    pub value_ty: Type<'a>,
    #[dtype(strip = "smt.array")]
    pub result: Type<'a>,
}
