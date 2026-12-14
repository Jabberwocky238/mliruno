use super::*;

/// Checks if the `nvgpu.mbarrier` has completed its current phase.
#[mlir::op(
    "nvgpu.mbarrier.test.wait",
    format = "$barriers `[` $mbarId `]` `,` $token attr-dict `:` type($barriers) `,` type($token)",
    traits(AnyTypeOf<NVGPU_MBarrierGroup>(barriers), AnyTypeOf<NVGPU_MBarrierToken>(token), Index(mbar_id), I1(wait_complete))
)]
pub struct MBarrierTestWaitOp {
    #[dtype(stripped = "!nvgpu.mbarrier.group")]
    pub barriers: ValueId,
    #[dtype(stripped = "!nvgpu.mbarrier.token")]
    pub token: ValueId,
    #[name = "mbarId"]
    #[dtype(is = index)]
    pub mbar_id: ValueId,
    #[name = "waitComplete"]
    #[dtype(is = i1)]
    pub wait_complete: Type<'static>,
}
