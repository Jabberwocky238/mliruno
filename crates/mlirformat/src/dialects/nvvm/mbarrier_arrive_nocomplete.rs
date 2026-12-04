#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.mbarrier.arrive.nocomplete`: MBarrier Arrive No-Complete Operation
///
/// The `nvvm.mbarrier.arrive.nocomplete` operation performs an arrive-on operation
/// on the *mbarrier object* with the guarantee that it will not cause the barrier to
/// complete its current phase. Uses the default `.release.cta` semantics. This release
/// pattern establishes memory ordering for operations occurring in program order before
/// this arrive instruction by making operations from the current thread visible to
/// subsequent operations in other threads within the CTA. When other threads perform
/// corresponding acquire operations (like 'mbarrier.test.wait'), they synchronize with
/// this release pattern.
///
/// This operation causes the executing thread to signal its arrival at the barrier
/// with a specified count, but ensures that the barrier phase will not complete as
/// a result of this operation. The operation returns an opaque value that
/// captures the phase of the *mbarrier object* prior to the arrive-on operation.
///
/// The operation takes the following operands:
/// - `addr`: A pointer to the memory location of the *mbarrier object*. The `addr`
///   must be a pointer to generic or shared::cta memory. When it is generic, the
///   underlying address must be within the shared::cta memory space; otherwise
///   the behavior is undefined.
/// - `count`: Integer specifying the count argument to the arrive-on operation.
///   Must be in the valid range as specified in the *mbarrier object* contents.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-mbarrier-arrive)
#[mlir::op("nvvm.mbarrier.arrive.nocomplete", format = "$addr `,` $count attr-dict `:` qualified(type($addr)) `,` qualified(type($count)) `->` type($res)", results(res), kinds(operands = [K::Any, K::Integer], results = [K::Integer]))]
pub struct MBarrierArriveNocompleteOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(count_ty)]
    pub count: ValueId,
    pub addr_ty: Type<'a>,
    #[dtype(is = i32)]
    pub count_ty: Type<'a>,
    #[dtype(is = i64)]
    pub res: Type<'a>,
}
