use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.linker_options",
    format = "$options attr-dict",
    verify(LinkerOptions(options))
)]
pub struct LinkerOptionsOp {
    pub options: Attr,
}
