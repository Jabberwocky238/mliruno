#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.mbarrier.arrive.expect_tx`: MBarrier Arrive with Expected Transaction Count
///
/// The `nvvm.mbarrier.arrive.expect_tx` operation performs an expect-tx operation
/// followed by an arrive-on operation on the *mbarrier object*. Uses the default
/// `.release.cta` semantics. This release pattern establishes memory ordering for
/// operations occurring in program order before this arrive instruction by making
/// operations from the current thread visible to subsequent operations in other
/// threads within the CTA. When other threads perform corresponding acquire operations
/// (like 'mbarrier.test.wait'), they synchronize with this release pattern.
///
/// This operation first performs an expect-tx operation with the specified transaction
/// count, then performs an arrive-on operation with an implicit count of 1. The
/// expect-tx operation increases the expect-count of the *mbarrier object* by the
/// specified value (i.e. `txcount`), setting the current phase to expect and track
/// the completion of additional asynchronous transactions.
///
/// The operation takes the following operands:
/// - `addr`: A pointer to the memory location of the *mbarrier object*. Uses generic
///   addressing, but the address must still be in the shared memory space.
/// - `txcount`: An unsigned integer specifying the expected transaction count
///   for the expect-tx operation. This represents the number of asynchronous transactions
///   expected to complete before the barrier phase completes.
/// - `scope`: This specifies the set of threads that directly observe the memory
///   synchronizing effect of the `mbarrier.test.wait` operation.
/// - `relaxed`: When set to true, the `arrive` operation has relaxed memory semantics
///   and does not provide any ordering or visibility guarantees.
/// - `predicate`: Optional predicate for conditional execution used only when lowering to
///   inline-ptx.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-mbarrier-arrive-drop)
#[mlir::op("nvvm.mbarrier.arrive.expect_tx", format = "$addr `,` $txcount (`,` `predicate` `=` $predicate^)? attr-dict `:` type($addr, $txcount, $predicate) (`->` type($res)^)?", results(res), ods("scope" = C::DialectCases("nvvm.mem_scope", Pick::OneOf(&["cta", "cluster", "gpu", "sys"])), "relaxed" = C::Bool))]
pub struct MBarrierArriveExpectTxOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(txcount_ty)]
    pub txcount: ValueId,
    #[slot(predicate_ty)]
    pub predicate: Vec<ValueId>,
    #[attr(dialect = "nvvm.mem_scope", default = "<cta>")]
    pub scope: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub relaxed: Option<Attribute<'a>>,
    pub addr_ty: Type<'a>,
    #[dtype(is = i32)]
    pub txcount_ty: Type<'a>,
    #[dtype(is = i1)]
    pub predicate_ty: Type<'a>,
    #[dtype(is = i64)]
    pub res: Vec<Type<'a>>,
}
