use super::*;

#[mlir::op(
    "linalg.index",
    format = "$dim attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct IndexOp {
    #[attr(int = "i64")]
    pub dim: Attribute<'static>,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
