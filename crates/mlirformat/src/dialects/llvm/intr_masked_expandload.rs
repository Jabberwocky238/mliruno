use super::*;

#[mlir::op(
    "llvm.intr.masked.expandload", generic_only,
    results(res)
)]
pub struct masked_expandload {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(passthru_ty)]
    pub passthru: ValueId,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    pub ptr_ty: Type<'static>,
    pub mask_ty: Type<'static>,
    pub passthru_ty: Type<'static>,
    pub res: Type<'static>,
}
