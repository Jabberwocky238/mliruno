use super::*;

#[mlir::op(
    "memref.store",
    format = "$value `,` $memref `[` $indices `]` attr-dict `:` type($memref)",
    traits(MemRefsNormalizable)
)]
pub struct StoreOp {
    #[dtype(el = memref)]
    pub value: ValueId,
    pub memref: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[attr(default = "false", optional)]
    pub nontemporal: Option<Attribute<'static>>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
}
