#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.mbarrier.try_wait.parity`: Waits for the `nvgpu.mbarrier` to complete its current phase.
///
/// Checks whether the mbarrier object has completed the phase. It is a
/// potentially blocking instruction which tests for the completion of the
/// phase. Suspended thread resumes execution when the specified phase completes
/// OR before the phase completes following a system-dependent time limit.
///
/// The `$phaseParity` specifies either even phase (0) or odd phase (1) to
/// wait.
///
/// Example:
/// ```mlir
///   nvgpu.mbarrier.try_wait.parity %barrier, %phaseParity, %ticks : !nvgpu.mbarrier.barrier<memorySpace = #gpu.address_space<workgroup>>
/// ```
#[mlir::op("nvgpu.mbarrier.try_wait.parity", format = "$barriers `[` $mbarId `]` `,` $phaseParity `,` $ticks attr-dict `:` type($barriers)", kinds(operands = [K::Any, K::Integer, K::Index, K::Index]))]
pub struct MBarrierTryWaitParityOp<'a> {
    #[slot(barriers_ty)]
    pub barriers: ValueId,
    #[slot(phase_parity_ty, name = "phaseParity")]
    pub phase_parity: ValueId,
    #[slot(ticks_ty)]
    pub ticks: ValueId,
    #[slot(mbar_id_ty, name = "mbarId")]
    pub mbar_id: ValueId,
    #[dtype(strip = "nvgpu.mbarrier.group")]
    pub barriers_ty: Type<'a>,
    #[dtype(is = i1)]
    pub phase_parity_ty: Type<'a>,
    #[dtype(is = index)]
    pub ticks_ty: Type<'a>,
    #[dtype(is = index)]
    pub mbar_id_ty: Type<'a>,
}
