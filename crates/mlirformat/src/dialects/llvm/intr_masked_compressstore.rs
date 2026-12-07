use super::*;

#[mlir::op(
    "llvm.intr.masked.compressstore",
    generic_only
)]
pub struct masked_compressstore {
    pub value: ValueId,
    pub ptr: ValueId,
    pub mask: ValueId,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
}
