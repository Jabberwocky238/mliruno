#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.mbarrier.try_wait`: MBarrier try wait on state or phase with an optional timelimit
///
/// The `nvvm.mbarrier.try_wait` operation checks whether the specified
/// *mbarrier object* at `addr` has completed the given phase. Note that
/// unlike the `nvvm.mbarrier.test.wait` operation, the try_wait operation
/// is a potentially-blocking one. If the phase is not yet complete, the
/// calling thread may be suspended. A suspended thread resumes execution
/// once the phase completes or when a system-defined timeout occurs.
/// Optionally, the `ticks` operand can be used to provide a custom timeout
/// (in nanoseconds), overriding the system-defined one. The semantics of
/// this operation and its operands are otherwise similar to those of the
/// `nvvm.mbarrier.test.wait` Op.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#parallel-synchronization-and-communication-instructions-mbarrier-test-wait-try-wait)
#[mlir::op("nvvm.mbarrier.try_wait", format = "$addr `,` $stateOrPhase (`,` $ticks^)? attr-dict `:` type($addr, $stateOrPhase, $ticks) `->` type($res)", results(res), ods("scope" = C::DialectCases("nvvm.mem_scope", Pick::OneOf(&["cta", "cluster", "gpu", "sys"])), "relaxed" = C::Bool), kinds(results = [K::Integer]))]
pub struct MBarrierTryWaitOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(state_or_phase_ty, name = "stateOrPhase")]
    pub state_or_phase: ValueId,
    #[slot(ticks_ty)]
    pub ticks: Vec<ValueId>,
    #[attr(dialect = "nvvm.mem_scope", default = "<cta>")]
    pub scope: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub relaxed: Option<Attribute<'a>>,
    pub addr_ty: Type<'a>,
    pub state_or_phase_ty: Type<'a>,
    #[dtype(is = i32)]
    pub ticks_ty: Type<'a>,
    #[dtype(is = i1)]
    pub res: Type<'a>,
}
