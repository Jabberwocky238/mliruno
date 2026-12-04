#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.mbarrier.arrive.expect_tx`: Performs expect_tx operation on the `nvgpu.mbarrier.arrive`
///
/// A thread executing the Op performs an expect-tx operation on the mbarrier
/// object at the location specified by the address operand $barrier. The
/// expect-tx operation, with an $txcount argument, increases the tx-count of
/// an mbarrier object by the value specified by $txcount. This makes the
/// current phase of the mbarrier object to expect and track the completion of
/// additional asynchronous transactions.
///
/// The `$txCount` specifies the number of element to the expect-tx operation.
///
/// Example:
/// ```mlir
///   nvgpu.mbarrier.arrive.expect_tx %barrier, %ic0 : !nvgpu.mbarrier.barrier<memorySpace = #gpu.address_space<workgroup>>
/// ```
#[mlir::op("nvgpu.mbarrier.arrive.expect_tx", format = "$barriers `[` $mbarId `]` `,` $txcount (`,` `predicate` `=` $predicate^)? attr-dict `:` type($barriers)")]
pub struct MBarrierArriveExpectTxOp<'a> {
    #[slot(barriers_ty)]
    pub barriers: ValueId,
    #[slot(txcount_ty)]
    pub txcount: ValueId,
    #[slot(mbar_id_ty, name = "mbarId")]
    pub mbar_id: ValueId,
    #[slot(predicate_ty)]
    pub predicate: Vec<ValueId>,
    #[dtype(strip = "nvgpu.mbarrier.group")]
    pub barriers_ty: Type<'a>,
    #[dtype(is = index)]
    pub txcount_ty: Type<'a>,
    #[dtype(is = index)]
    pub mbar_id_ty: Type<'a>,
    #[dtype(is = i1)]
    pub predicate_ty: Type<'a>,
}
