use super::*;

#[mlir::op(
    "memref.distinct_objects",
    format = "$operands attr-dict `:` type($operands)",
    traits(Pure, DistinctObjects(operands, results))
)]
pub struct DistinctObjectsOp {
    pub operands: Vec<ValueId>,
    #[dtype(eq = operands)]
    pub results: Vec<Ty>,
}
