use super::*;

#[mlir::op(
    "linalg.index",
    format = "$dim attr-dict `:` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct IndexOp {
    #[attr(int = "i64")]
    pub dim: Attribute<'static>,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
