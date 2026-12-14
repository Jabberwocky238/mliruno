use super::*;

#[mlir::op(
    "vector.to_elements",
    format = "$source attr-dict `:` type($source)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyVectorOfAnyRank(source))
)]
pub struct ToElementsOp {
    pub source: ValueId,
    #[dtype(el = source)]
    pub elements: Vec<Type<'static>>,
}
