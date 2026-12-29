use super::*;

#[mlir::op(
    "llvm.blocktag",
    format = "$tag attr-dict"
)]
pub struct BlockTagOp {
    pub tag: BlockTagAttr,
}
