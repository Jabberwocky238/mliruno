use super::*;

/// Waits for the `nvgpu.mbarrier` to complete its current phase.
#[mlir::op(
    "nvgpu.mbarrier.try_wait.parity",
    format = "$barriers `[` $mbarId `]` `,` $phaseParity `,` $ticks attr-dict `:` type($barriers)",
    traits(AnyTypeOf<NVGPU_MBarrierGroup>(barriers), I1(phase_parity), Index(ticks), Index(mbar_id))
)]
pub struct MBarrierTryWaitParityOp {
    #[dtype(stripped = "!nvgpu.mbarrier.group")]
    pub barriers: ValueId,
    #[name = "phaseParity"]
    #[dtype(is = i1)]
    pub phase_parity: ValueId,
    #[dtype(is = index)]
    pub ticks: ValueId,
    #[name = "mbarId"]
    #[dtype(is = index)]
    pub mbar_id: ValueId,
}
