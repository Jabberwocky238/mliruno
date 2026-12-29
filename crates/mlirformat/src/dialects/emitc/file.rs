use super::*;

use mlircontext::Attr;

/// A file container operation
#[mlir::op(
    "emitc.file",
    format = "$id attr-dict-with-keyword $bodyRegion",
    traits(HasOnlyGraphRegion, IsIsolatedFromAbove, NoRegionArguments, NoTerminator, SingleBlock, SymbolTable)
)]
pub struct FileOp {
    pub id: Attr,
    #[name = "bodyRegion"]
    pub body_region: RegionId,
}
