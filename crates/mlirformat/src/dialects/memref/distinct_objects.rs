use super::*;

#[mlir::op(
    "memref.distinct_objects",
    format = "$operands attr-dict `:` type($operands)",
    traits(Pure, DistinctObjects(operands, results), AllTypesMatch(operands, results))
)]
pub struct DistinctObjectsOp {
    pub operands: Vec<ValueId>,
    pub results: Vec<Ty>,
}
