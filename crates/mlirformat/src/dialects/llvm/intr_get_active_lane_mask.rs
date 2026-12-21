use super::*;

#[mlir::op(
    "llvm.intr.get.active.lane.mask",
    format = "$base `,` $n attr-dict `:` type($base) `,` type($n) `to` type($res)",
    traits(Pure, AnySignlessInteger(base), AnySignlessInteger(n), LLVM_Type(res))
)]
pub struct GetActiveLaneMaskOp {
    pub base: ValueId,
    pub n: ValueId,
    pub res: Ty,
}
