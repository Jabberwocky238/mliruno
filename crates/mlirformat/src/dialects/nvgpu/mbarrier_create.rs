use super::*;

/// Creates a `nvgpu.mbarrier` object.
#[mlir::op(
    "nvgpu.mbarrier.create",
    format = "attr-dict `->` type($barriers)",
    traits(AnyTypeOf<NVGPU_MBarrierGroup>(barriers))
)]
pub struct MBarrierCreateOp {
    #[dtype(stripped = "!nvgpu.mbarrier.group")]
    pub barriers: Type<'static>,
}
