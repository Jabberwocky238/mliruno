use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.umax",
    generic_only,
    traits(Pure, SameOperandsAndResultElementType)
)]
pub struct VectorReduceUMaxOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Ty,
}
