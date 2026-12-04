#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.barrier`: CTA Barrier Synchronization Op
///
/// The `nvvm.barrier` operation performs barrier synchronization and communication
/// within a CTA (Cooperative Thread Array). It causes executing threads to wait for
/// all non-exited threads participating in the barrier to arrive.
///
/// The operation takes the following optional operands and attributes:
///
/// - `barrierId`: Specifies a logical barrier resource with value 0 through 15.
///   Each CTA instance has sixteen barriers numbered 0..15. Defaults to 0 if not specified.
/// - `numberOfThreads`: Specifies the number of threads participating in the barrier.
///   When specified, the value must be a multiple of the warp size. If not specified,
///   all threads in the CTA participate in the barrier.
/// - `aligned`: Selects between the `.aligned` and non-`.aligned` forms of the
///   underlying `@llvm.nvvm.barrier.cta.*` intrinsic family. Defaults to true,
///   which requires every thread in the CTA to reach this same barrier
///   instruction, otherwise the behavior is undefined. Set it to false to emit
///   the non-`.aligned` form.
///
/// Reduction variants of the barrier instruction are modeled by the
/// `nvvm.barrier.reduction` op.
///
/// The barrier operation guarantees that when the barrier completes, prior memory
/// accesses requested by participating threads are performed relative to all threads
/// participating in the barrier. It also ensures that no new memory access is
/// requested by participating threads before the barrier completes.
///
/// When a barrier completes, the waiting threads are restarted without delay, and
/// the barrier is reinitialized so that it can be immediately reused.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-bar)
#[mlir::op("nvvm.barrier", format = "(`id` `=` $barrierId^)? (`number_of_threads` `=` $numberOfThreads^)? attr-dict", traits(AttrSizedOperandSegments), ods("aligned" = C::Bool))]
pub struct BarrierOp<'a> {
    #[slot(barrier_id_ty, name = "barrierId")]
    pub barrier_id: Vec<ValueId>,
    #[slot(number_of_threads_ty, name = "numberOfThreads")]
    pub number_of_threads: Vec<ValueId>,
    #[attr(default = "true")]
    pub aligned: Option<Attribute<'a>>,
    #[dtype(is = i32)]
    pub barrier_id_ty: Type<'a>,
    #[dtype(is = i32)]
    pub number_of_threads_ty: Type<'a>,
}
