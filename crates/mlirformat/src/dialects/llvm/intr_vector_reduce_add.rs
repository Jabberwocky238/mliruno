use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.add",
    generic_only,
    traits(Pure, SameOperandsAndResultElementType)
)]
pub struct VectorReduceAddOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Ty,
}
