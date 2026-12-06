use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "vector.mask",
    results(results),
    traits(HasRecursiveMemoryEffects, NoRegionArguments, SingleBlock)
)]
pub struct MaskOp {
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(passthru_ty)]
    pub passthru: Vec<ValueId>,
    #[region(name = "maskRegion")]
    pub mask_region: RegionId,
    pub mask_ty: Type<'static>,
    pub passthru_ty: Vec<Type<'static>>,
    pub results: Vec<Type<'static>>,
}
