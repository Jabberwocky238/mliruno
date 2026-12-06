use super::*;

#[mlir::op(
    "llvm.named_metadata",
    format = "$metadata_name $nodes attr-dict"
)]
pub struct NamedMetadataOp {
    pub metadata_name: Attribute<'static>,
    pub nodes: Attribute<'static>,
}
