use super::*;

#[mlir::op(
    "llvm.intr.masked.expandload",
    generic_only
)]
pub struct masked_expandload {
    pub ptr: ValueId,
    pub mask: ValueId,
    pub passthru: ValueId,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
