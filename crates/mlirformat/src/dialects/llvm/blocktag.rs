use super::*;

#[mlir::op(
    "llvm.blocktag",
    format = "$tag attr-dict",
    traits(BlockTag(tag))
)]
pub struct BlockTagOp {
    #[attr(dialect = "llvm.blocktag")]
    pub tag: Attribute<'static>,
}
