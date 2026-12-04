#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.atomic_rmw`: atomic read-modify-write operation
///
/// The `memref.atomic_rmw` operation provides a way to perform a read-modify-write
/// sequence that is free from data races. The kind enumeration specifies the
/// modification to perform. The value operand represents the new value to be
/// applied during the modification. The memref operand represents the buffer
/// that the read and write will be performed against, as accessed by the
/// specified indices. The arity of the indices is the rank of the memref. The
/// result represents the latest value that was stored.
///
/// Example:
///
/// ```mlir
/// %x = memref.atomic_rmw "addf" %value, %I[%i] : (f32, memref<10xf32>) -> f32
/// ```
#[mlir::op("memref.atomic_rmw", format = "$kind $value `,` $memref `[` $indices `]` attr-dict `:` `(` type($value) `,` type($memref) `)` `->` type($result)", results(result), effects(read(operand = 2), write(operand = 2)), ods("kind" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]) }))]
pub struct AtomicRMWOp<'a> {
    #[slot(result)]
    pub value: ValueId,
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[attr(int = "i64")]
    pub kind: AtomicRMWKind,
    pub memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    #[dtype(el = memref_ty)]
    pub result: Type<'a>,
}
