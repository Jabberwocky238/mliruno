#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.mbarrier.complete_tx`: MBarrier complete-tx Operation
///
/// The `nvvm.mbarrier.complete_tx` operation decrements the transaction
/// count of the *mbarrier object* at `addr` by `txcount`. It also signals
/// the completion of asynchronous transactions that were tracked by the
/// current phase. The `scope` specifies the set of threads that can directly
/// observe the memory synchronizing effect of the `mbarrier.complete_tx`
/// operation. `CTA` and `CLUSTER` are the only allowed values for `scope`.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-mbarrier-complete-tx)
#[mlir::op("nvvm.mbarrier.complete_tx", format = "$addr `,` $txcount attr-dict `:` qualified(type($addr)) `,` qualified(type($txcount))", ods("scope" = C::DialectCases("nvvm.mem_scope", Pick::OneOf(&["cta", "cluster", "gpu", "sys"]))), kinds(operands = [K::Any, K::Integer]))]
pub struct MBarrierCompleteTxOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(txcount_ty)]
    pub txcount: ValueId,
    #[attr(dialect = "nvvm.mem_scope", default = "<cta>")]
    pub scope: Option<Attribute<'a>>,
    pub addr_ty: Type<'a>,
    #[dtype(is = i32)]
    pub txcount_ty: Type<'a>,
}
