use super::*;

#[mlir::op(
    "vector.deinterleave",
    format = "$source attr-dict `:` type($source) `->` type($res1)",
    traits(Pure, AnyVectorOfNonZeroRank(source), AnyVectorOfNonZeroRank(res1), AnyVectorOfNonZeroRank(res2), AllTypesMatch(res1, res2))
)]
pub struct DeinterleaveOp {
    pub source: ValueId,
    pub res1: Ty,
    pub res2: Ty,
}
