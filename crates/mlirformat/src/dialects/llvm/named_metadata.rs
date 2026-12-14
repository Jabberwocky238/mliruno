use super::*;

#[mlir::op(
    "llvm.named_metadata",
    format = "$metadata_name $nodes attr-dict",
    traits(StrAttr(metadata_name), ArrayAttr(nodes))
)]
pub struct NamedMetadataOp {
    pub metadata_name: Attribute<'static>,
    pub nodes: Attribute<'static>,
}
