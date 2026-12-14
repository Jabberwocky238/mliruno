use super::*;

#[mlir::op(
    "memref.store",
    format = "$value `,` $memref `[` $indices `]` attr-dict `:` type($memref)",
    traits(MemRefsNormalizable, IndexedAccess(memref, indices), Writes(memref))
)]
pub struct StoreOp {
    #[dtype(el = memref)]
    pub value: ValueId,
    pub memref: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[attr(default = "false")]
    pub nontemporal: Option<Attribute<'static>>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
}
