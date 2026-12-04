#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Thread that executes this op announces their arrival at the barrier with
/// given id and continue their execution.
///
/// The default barrier id is 0 that is similar to `nvvm.barrier` Op. When
/// `barrierId` is not present, the default barrier id is used.
///
/// The `aligned` attribute, which defaults to `true`, generates the aligned
/// form of the barrier (all threads in the CTA execute the same barrier
/// instruction). When set to `false`, the unaligned form is generated.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-bar)
#[mlir::op("nvvm.barrier.arrive", format = "(`id` `=` $barrierId^)? `number_of_threads` `=` $numberOfThreads attr-dict", ods("aligned" = C::Bool))]
pub struct BarrierArriveOp<'a> {
    #[slot(barrier_id_ty, name = "barrierId")]
    pub barrier_id: Vec<ValueId>,
    #[slot(number_of_threads_ty, name = "numberOfThreads")]
    pub number_of_threads: ValueId,
    #[attr(default = "true")]
    pub aligned: Option<Attribute<'a>>,
    #[dtype(is = i32)]
    pub barrier_id_ty: Type<'a>,
    #[dtype(is = i32)]
    pub number_of_threads_ty: Type<'a>,
}
