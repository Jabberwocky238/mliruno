use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.smax",
    generic_only,
    traits(Pure, SameOperandsAndResultElementType)
)]
pub struct VectorReduceSMaxOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Ty,
}
