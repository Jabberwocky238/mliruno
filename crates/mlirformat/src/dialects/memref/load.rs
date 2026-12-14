use super::*;

#[mlir::op(
    "memref.load",
    format = "$memref `[` $indices `]` attr-dict `:` type($memref)",
    traits(MemRefsNormalizable, IndexedAccess(memref, indices), Reads(memref))
)]
pub struct LoadOp {
    pub memref: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[attr(default = "false")]
    pub nontemporal: Option<Attribute<'static>>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub invariant: Option<Attribute<'static>>,
    #[dtype(el = memref)]
    pub result: Type<'static>,
}
