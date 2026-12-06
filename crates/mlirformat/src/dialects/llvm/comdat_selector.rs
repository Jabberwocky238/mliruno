use super::*;

#[mlir::op(
    "llvm.comdat_selector",
    format = "$sym_name $comdat attr-dict"
)]
pub struct ComdatSelectorOp {
    #[attr(symbol)]
    pub sym_name: Attribute<'static>,
    #[attr(int = "i64")]
    pub comdat: Comdat,
}
