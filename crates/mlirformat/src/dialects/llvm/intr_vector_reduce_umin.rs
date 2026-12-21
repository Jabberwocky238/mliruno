use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.umin",
    generic_only,
    traits(Pure, SameOperandsAndResultElementType)
)]
pub struct VectorReduceUMinOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Ty,
}
