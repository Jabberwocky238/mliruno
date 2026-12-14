use super::*;

/// Initialize the `nvgpu.mbarrier`.
#[mlir::op(
    "nvgpu.mbarrier.init",
    format = "$barriers `[` $mbarId `]` `,` $count (`,` `predicate` `=` $predicate^)? attr-dict `:` type($barriers)",
    traits(AnyTypeOf<NVGPU_MBarrierGroup>(barriers), Index(count), Index(mbar_id), I1(predicate))
)]
pub struct MBarrierInitOp {
    #[dtype(stripped = "!nvgpu.mbarrier.group")]
    pub barriers: ValueId,
    #[dtype(is = index)]
    pub count: ValueId,
    #[name = "mbarId"]
    #[dtype(is = index)]
    pub mbar_id: ValueId,
    #[dtype(is = i1)]
    pub predicate: Option<ValueId>,
}
