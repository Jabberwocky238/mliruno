use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.named_metadata",
    format = "$metadata_name $nodes attr-dict",
    traits(StrAttr(metadata_name), ArrayAttr(nodes))
)]
pub struct NamedMetadataOp {
    pub metadata_name: Attr,
    pub nodes: Attr,
}
