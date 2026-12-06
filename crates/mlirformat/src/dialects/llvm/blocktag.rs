use super::*;

#[mlir::op(
    "llvm.blocktag",
    format = "$tag attr-dict"
)]
pub struct BlockTagOp {
    #[attr(dialect = "llvm.blocktag")]
    pub tag: Attribute<'static>,
}
