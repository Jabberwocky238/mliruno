use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.intr.dbg.label",
    format = "$label attr-dict",
    traits(DbgLabel(label))
)]
pub struct DbgLabelOp {
    #[attr(dialect = "llvm.di_label")]
    pub label: Attr,
}
