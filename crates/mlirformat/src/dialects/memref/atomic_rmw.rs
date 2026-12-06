use super::*;

#[mlir::op(
    "memref.atomic_rmw",
    format = "$kind $value `,` $memref `[` $indices `]` attr-dict `:` `(` type($value) `,` type($memref) `)` `->` type($result)",
    traits(AllTypesMatch(value, result))
)]
pub struct AtomicRMWOp {
    pub value: ValueId,
    pub memref: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[attr(int = "i64")]
    pub kind: AtomicRMWKind,
    #[dtype(el = memref)]
    pub result: Type<'static>,
}
