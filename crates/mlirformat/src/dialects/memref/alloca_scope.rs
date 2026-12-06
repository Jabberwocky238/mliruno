use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "memref.alloca_scope",
    results(results),
    traits(AutomaticAllocationScope, HasRecursiveMemoryEffects, NoRegionArguments, SingleBlock)
)]
pub struct AllocaScopeOp {
    #[region(name = "bodyRegion")]
    pub body_region: RegionId,
    pub results: Vec<Type<'static>>,
}
