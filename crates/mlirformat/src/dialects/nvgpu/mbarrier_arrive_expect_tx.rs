use super::*;

/// Performs expect_tx operation on the `nvgpu.mbarrier.arrive`
#[mlir::op(
    "nvgpu.mbarrier.arrive.expect_tx",
    format = "$barriers `[` $mbarId `]` `,` $txcount (`,` `predicate` `=` $predicate^)? attr-dict `:` type($barriers)",
    traits(AnyTypeOf<NVGPU_MBarrierGroup>(barriers), Index(txcount), Index(mbar_id), I1(predicate))
)]
pub struct MBarrierArriveExpectTxOp {
    #[dtype(stripped = "!nvgpu.mbarrier.group")]
    pub barriers: ValueId,
    #[dtype(is = index)]
    pub txcount: ValueId,
    #[name = "mbarId"]
    #[dtype(is = index)]
    pub mbar_id: ValueId,
    #[dtype(is = i1)]
    pub predicate: Option<ValueId>,
}
