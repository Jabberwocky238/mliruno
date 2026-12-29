use super::*;

#[mlir::op(
    "llvm.intr.dbg.label",
    format = "$label attr-dict"
)]
pub struct DbgLabelOp {
    pub label: DILabel,
}
