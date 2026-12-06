use super::*;

#[mlir::op(
    "llvm.intr.masked.compressstore", generic_only
)]
pub struct masked_compressstore {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    pub value_ty: Type<'static>,
    pub ptr_ty: Type<'static>,
    pub mask_ty: Type<'static>,
}
