use super::*;

/// Return a pointer to an `nvgpu.mbarrier`.
#[mlir::op(
    "nvgpu.mbarrier.get",
    format = "$barriers `[` $mbarId `]` attr-dict `:` type($barriers) `->` type($mbarrierPointer)"
)]
pub struct MBarrierGetOp {
    #[dtype(stripped = "!nvgpu.mbarrier.group")]
    pub barriers: ValueId,
    #[name = "mbarId"]
    #[dtype(is = index)]
    pub mbar_id: ValueId,
    #[name = "mbarrierPointer"]
    pub mbarrier_pointer: Type<'static>,
}
