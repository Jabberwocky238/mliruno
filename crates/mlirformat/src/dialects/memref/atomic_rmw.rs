use super::*;

#[mlir::op(
    "memref.atomic_rmw",
    format = "$kind $value `,` $memref `[` $indices `]` attr-dict `:` `(` type($value) `,` type($memref) `)` `->` type($result)",
    results(result)
)]
pub struct AtomicRMWOp {
    #[slot(result)]
    pub value: ValueId,
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[attr(int = "i64")]
    pub kind: AtomicRMWKind,
    pub memref_ty: Type<'static>,
    #[dtype(is = index)]
    pub indices_ty: Type<'static>,
    #[dtype(el = memref_ty)]
    pub result: Type<'static>,
}
