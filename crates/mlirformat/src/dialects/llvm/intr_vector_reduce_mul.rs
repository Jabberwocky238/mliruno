use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.mul",
    generic_only,
    traits(Pure, SameOperandsAndResultElementType)
)]
pub struct VectorReduceMulOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Ty,
}
