use super::*;

/// Performs arrive operation on the `nvgpu.mbarrier.arrive.nocomplete` as non-blocking.
#[mlir::op(
    "nvgpu.mbarrier.arrive.nocomplete",
    format = "$barriers `[` $mbarId `]` `,` $count attr-dict `:` type($barriers) `->` type($token)",
    traits(AnyTypeOf<NVGPU_MBarrierGroup>(barriers), Index(mbar_id), Index(count), AnyTypeOf<NVGPU_MBarrierToken>(token))
)]
pub struct MBarrierArriveNoCompleteOp {
    #[dtype(stripped = "!nvgpu.mbarrier.group")]
    pub barriers: ValueId,
    #[name = "mbarId"]
    #[dtype(is = index)]
    pub mbar_id: ValueId,
    #[dtype(is = index)]
    pub count: ValueId,
    #[dtype(stripped = "!nvgpu.mbarrier.token")]
    pub token: Type<'static>,
}
