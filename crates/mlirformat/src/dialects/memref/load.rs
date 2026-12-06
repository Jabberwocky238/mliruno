use super::*;

#[mlir::op(
    "memref.load",
    format = "$memref `[` $indices `]` attr-dict `:` type($memref)",
    results(result),
    traits(MemRefsNormalizable)
)]
pub struct LoadOp {
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[attr(default = "false", optional)]
    pub nontemporal: Option<Attribute<'static>>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    #[attr(default = "false", optional)]
    pub invariant: Option<Attribute<'static>>,
    pub memref_ty: Type<'static>,
    #[dtype(is = index)]
    pub indices_ty: Type<'static>,
    #[dtype(el = memref_ty)]
    pub result: Type<'static>,
}
