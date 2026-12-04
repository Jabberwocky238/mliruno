#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.mbarrier.init`: MBarrier Initialization Op
///
/// The `nvvm.mbarrier.init` operation initializes an *mbarrier object* at the specified
/// memory location.
///
/// This operation initializes the *mbarrier object* with the following state:
/// - Current phase: 0
/// - Expected arrival count: `count`
/// - Pending arrival count: `count`
/// - Transaction count (tx-count): 0
///
/// The operation takes the following operands:
/// - `addr`: A pointer to the memory location of the *mbarrier object*. The `addr`
///   must be a pointer to generic or shared::cta memory. When it is generic, the
///   underlying address must be within the shared::cta memory space; otherwise
///   the behavior is undefined.
/// - `count`: Integer specifying the number of threads that will participate in barrier
///   synchronization. Must be in the range [1, 2²⁰ - 1].
/// - `predicate`: Optional predicate for conditional execution.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-mbarrier-init)
#[mlir::op("nvvm.mbarrier.init", format = "$addr `,` $count (`,` `predicate` `=` $predicate^)? attr-dict `:` type($addr, $count, $predicate)")]
pub struct MBarrierInitOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(count_ty)]
    pub count: ValueId,
    #[slot(predicate_ty)]
    pub predicate: Vec<ValueId>,
    pub addr_ty: Type<'a>,
    #[dtype(is = i32)]
    pub count_ty: Type<'a>,
    #[dtype(is = i1)]
    pub predicate_ty: Type<'a>,
}
