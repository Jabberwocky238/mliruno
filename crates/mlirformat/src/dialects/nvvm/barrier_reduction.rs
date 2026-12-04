#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.barrier.reduction`: CTA Barrier Reduction Op
///
/// The `nvvm.barrier.reduction` operation performs barrier synchronization with a
/// reduction across the per-thread predicates contributed by participating threads
/// in a CTA.
///
/// - `barrierId`: Specifies a logical barrier resource with value 0 through 15.
///   Optional; defaults to barrier id 0 when not specified.
/// - `reductionOp`: The reduction kind (`popc`, `and`, `or`) applied across the
///   per-thread predicates.
/// - `reductionPredicate`: The per-thread i32 predicate. It is compared against
///   zero to form the i1 value fed into the reduction.
/// - `aligned`: Selects between the `.aligned` and non-`.aligned` forms of the
///   underlying `@llvm.nvvm.barrier.cta.red.*` intrinsic family. Defaults to
///   true, which requires every thread in the CTA to reach this same barrier
///   instruction, otherwise the behavior is undefined. Set it to false to emit
///   the non-`.aligned` form.
///
/// The result is the i32 reduction value computed across all threads
/// participating in the barrier.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-bar)
#[mlir::op("nvvm.barrier.reduction", format = "qualified($reductionOp) $reductionPredicate (`id` `=` $barrierId^)? `->` type($res) attr-dict", results(res), ods("reductionOp" = C::DialectCases("nvvm.reduction", Pick::OneOf(&["popc", "and", "or"])), "aligned" = C::Bool), kinds(results = [K::Integer]))]
pub struct BarrierReductionOp<'a> {
    #[slot(barrier_id_ty, name = "barrierId")]
    pub barrier_id: Vec<ValueId>,
    #[slot(reduction_predicate_ty, name = "reductionPredicate")]
    pub reduction_predicate: ValueId,
    #[attr(name = "reductionOp", dialect = "nvvm.reduction")]
    pub reduction_op: Attribute<'a>,
    #[attr(default = "true")]
    pub aligned: Option<Attribute<'a>>,
    #[dtype(is = i32)]
    pub barrier_id_ty: Type<'a>,
    #[dtype(is = i32)]
    pub reduction_predicate_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}
