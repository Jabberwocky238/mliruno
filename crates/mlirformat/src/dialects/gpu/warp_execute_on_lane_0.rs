use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "gpu.warp_execute_on_lane_0",
    results(results),
    traits(HasRecursiveMemoryEffects, SingleBlock)
)]
pub struct WarpExecuteOnLane0Op {
    #[slot(laneid_ty)]
    pub laneid: ValueId,
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    #[attr(int = "i64")]
    pub warp_size: Attribute<'static>,
    #[region(name = "warpRegion")]
    pub warp_region: RegionId,
    #[dtype(is = index)]
    pub laneid_ty: Type<'static>,
    pub args_ty: Vec<Type<'static>>,
    pub results: Vec<Type<'static>>,
}
