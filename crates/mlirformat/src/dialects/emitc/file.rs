use super::*;

/// A file container operation
#[mlir::op(
    "emitc.file",
    format = "$id attr-dict-with-keyword $bodyRegion",
    traits(HasOnlyGraphRegion, IsIsolatedFromAbove, NoRegionArguments, NoTerminator, SingleBlock, SymbolTable)
)]
pub struct FileOp {
    pub id: Attribute<'static>,
    #[name = "bodyRegion"]
    pub body_region: RegionId,
}
