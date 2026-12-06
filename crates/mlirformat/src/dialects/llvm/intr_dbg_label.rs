use super::*;

#[mlir::op(
    "llvm.intr.dbg.label",
    format = "$label attr-dict"
)]
pub struct DbgLabelOp {
    #[attr(dialect = "llvm.di_label")]
    pub label: Attribute<'static>,
}
