use super::*;

#[mlir::op(
    "llvm.intr.get.active.lane.mask",
    format = "$base `,` $n attr-dict `:` type($base) `,` type($n) `to` type($res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct GetActiveLaneMaskOp {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(n_ty)]
    pub n: ValueId,
    pub base_ty: Type<'static>,
    pub n_ty: Type<'static>,
    pub res: Type<'static>,
}
