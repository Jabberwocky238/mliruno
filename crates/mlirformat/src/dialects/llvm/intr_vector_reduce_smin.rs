use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.smin",
    generic_only,
    traits(Pure, SameOperandsAndResultElementType)
)]
pub struct VectorReduceSMinOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Ty,
}
