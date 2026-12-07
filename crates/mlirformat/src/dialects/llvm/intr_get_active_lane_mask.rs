use super::*;

#[mlir::op(
    "llvm.intr.get.active.lane.mask",
    format = "$base `,` $n attr-dict `:` type($base) `,` type($n) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct GetActiveLaneMaskOp {
    pub base: ValueId,
    pub n: ValueId,
    pub res: Type<'static>,
}
