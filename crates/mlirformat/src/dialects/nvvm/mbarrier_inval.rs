#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.mbarrier.inval`: MBarrier Invalidation Operation
///
/// The `nvvm.mbarrier.inval` operation invalidates an *mbarrier object* at the
/// specified memory location.
///
/// This operation marks the *mbarrier object* as invalid, making it safe to repurpose
/// the memory location for other uses or to reinitialize it as a new *mbarrier object*.
/// It is undefined behavior if the *mbarrier object* is already invalid.
///
/// The operation takes the following operand:
/// - `addr`: A pointer to the memory location of the *mbarrier object*. The `addr`
///   must be a pointer to generic or shared::cta memory. When it is generic, the
///   underlying address must be within the shared::cta memory space; otherwise
///   the behavior is undefined.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-mbarrier-inval)
#[mlir::op("nvvm.mbarrier.inval", format = "$addr attr-dict `:` qualified(type($addr))")]
pub struct MBarrierInvalOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    pub addr_ty: Type<'a>,
}
