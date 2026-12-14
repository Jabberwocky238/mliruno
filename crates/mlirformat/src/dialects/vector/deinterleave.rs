use super::*;

#[mlir::op(
    "vector.deinterleave",
    format = "$source attr-dict `:` type($source) `->` type($res1)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyVectorOfNonZeroRank(source), AnyVectorOfNonZeroRank(res1), AnyVectorOfNonZeroRank(res2))
)]
pub struct DeinterleaveOp {
    pub source: ValueId,
    pub res1: Type<'static>,
    #[dtype(eq = res1)]
    pub res2: Type<'static>,
}
