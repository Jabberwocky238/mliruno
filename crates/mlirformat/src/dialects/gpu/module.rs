use super::*;

#[mlir::op(
    "gpu.module",
    format = "$sym_name (`<` $offloadingHandler^ `>`)? ($targets^)? attr-dict-with-keyword $bodyRegion",
    traits(HasDefaultDLTIDataLayout, HasOnlyGraphRegion, IsIsolatedFromAbove, NoRegionArguments, NoTerminator, SingleBlock, SymbolTable)
)]
pub struct GPUModuleOp {
    #[attr(symbol)]
    pub sym_name: Attribute<'static>,
    pub targets: Option<Attribute<'static>>,
    #[attr(name = "offloadingHandler")]
    pub offloading_handler: Option<Attribute<'static>>,
    #[region(name = "bodyRegion")]
    pub body_region: RegionId,
}
