use super::*;

#[mlir::op(
    "llvm.intr.memset.inline", generic_only
)]
pub struct MemsetInlineOp {
    #[slot(dst_ty)]
    pub dst: ValueId,
    #[slot(val_ty)]
    pub val: ValueId,
    pub len: Attribute<'static>,
    #[attr(name = "isVolatile", int = "i1")]
    pub is_volatile: Attribute<'static>,
    pub access_groups: Option<Attribute<'static>>,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    pub dst_ty: Type<'static>,
    #[dtype(is = i8)]
    pub val_ty: Type<'static>,
}
