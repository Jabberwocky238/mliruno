#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.cp.async.mbarrier.arrive`: NVVM Dialect Op for cp.async.mbarrier.arrive
///
/// The `cp.async.mbarrier.arrive` Op makes the *mbarrier object* track
/// all prior cp.async operations initiated by the executing thread.
/// The `addr` operand specifies the address of the *mbarrier object*
/// in generic or shared::cta address space. When it is generic, the
/// underlying memory should fall within the shared::cta space;
/// otherwise the behavior is undefined. The `noinc` attr impacts
/// how the mbarrier's state is updated.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-cp-async-mbarrier-arrive)
#[mlir::op("nvvm.cp.async.mbarrier.arrive", format = "$addr attr-dict `:` qualified(type($addr))", ods("noinc" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }))]
pub struct CpAsyncMBarrierArriveOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[attr(int = "i1", default = "0")]
    pub noinc: Option<Attribute<'a>>,
    pub addr_ty: Type<'a>,
}
