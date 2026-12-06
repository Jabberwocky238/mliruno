use super::*;

#[mlir::op(
    "memref.store",
    format = "$value `,` $memref `[` $indices `]` attr-dict `:` type($memref)",
    traits(MemRefsNormalizable)
)]
pub struct StoreOp {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[attr(default = "false", optional)]
    pub nontemporal: Option<Attribute<'static>>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    #[dtype(el = memref_ty)]
    pub value_ty: Type<'static>,
    pub memref_ty: Type<'static>,
    #[dtype(is = index)]
    pub indices_ty: Type<'static>,
}
