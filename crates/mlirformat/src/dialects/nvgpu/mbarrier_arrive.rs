use super::*;

/// Performs arrive operation on the `nvgpu.mbarrier.arrive`.
#[mlir::op(
    "nvgpu.mbarrier.arrive",
    format = "$barriers `[` $mbarId `]` attr-dict `:` type($barriers) `->` type($token)",
    traits(AnyTypeOf<NVGPU_MBarrierGroup>(barriers), Index(mbar_id), AnyTypeOf<NVGPU_MBarrierToken>(token))
)]
pub struct MBarrierArriveOp {
    #[dtype(stripped = "!nvgpu.mbarrier.group")]
    pub barriers: ValueId,
    #[name = "mbarId"]
    #[dtype(is = index)]
    pub mbar_id: ValueId,
    #[dtype(stripped = "!nvgpu.mbarrier.token")]
    pub token: Type<'static>,
}
