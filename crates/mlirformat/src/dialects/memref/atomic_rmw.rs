use super::*;

#[mlir::op(
    "memref.atomic_rmw",
    format = "$kind $value `,` $memref `[` $indices `]` attr-dict `:` `(` type($value) `,` type($memref) `)` `->` type($result)",
    traits(AllTypesMatch(value, result), IndexedAccess(memref, indices), AtomicKind(kind, value), Reads(memref), Writes(memref))
)]
pub struct AtomicRMWOp {
    pub value: ValueId,
    pub memref: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    pub kind: AtomicRMWKind,
    #[dtype(map(memref, crate::Shaped::elem_of))]
    pub result: Ty,
}
