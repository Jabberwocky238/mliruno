use super::*;

#[mlir::op(
    "vector.to_elements",
    format = "$source attr-dict `:` type($source)",
    results(elements),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct ToElementsOp {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'static>,
    #[dtype(el = source_ty)]
    pub elements: Vec<Type<'static>>,
}
