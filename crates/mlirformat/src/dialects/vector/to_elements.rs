use super::*;

#[mlir::op(
    "vector.to_elements",
    format = "$source attr-dict `:` type($source)",
    traits(Pure, AnyVectorOfAnyRank(source))
)]
pub struct ToElementsOp {
    pub source: ValueId,
    #[dtype(map(source, crate::Shaped::elem_of))]
    pub elements: Vec<Ty>,
}
