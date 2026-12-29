use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.blocktag",
    format = "$tag attr-dict",
    traits(BlockTag(tag))
)]
pub struct BlockTagOp {
    #[attr(dialect = "llvm.blocktag")]
    pub tag: Attr,
}
