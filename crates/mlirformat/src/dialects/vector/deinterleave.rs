use super::*;

#[mlir::op(
    "vector.deinterleave",
    format = "$source attr-dict `:` type($source) `->` type($res1)",
    results(
        res1,
        res2
    ),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct DeinterleaveOp {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'static>,
    pub res1: Type<'static>,
    #[dtype(eq = res1)]
    pub res2: Type<'static>,
}
