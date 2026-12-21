use super::*;

#[mlir::op(
    "llvm.intr.vector.reduce.xor",
    generic_only,
    traits(Pure, SameOperandsAndResultElementType)
)]
pub struct VectorReduceXorOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Ty,
}
