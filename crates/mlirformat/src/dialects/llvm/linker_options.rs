use super::*;

#[mlir::op(
    "llvm.linker_options",
    format = "$options attr-dict",
    verify(LinkerOptions(options))
)]
pub struct LinkerOptionsOp {
    pub options: Attribute<'static>,
}
