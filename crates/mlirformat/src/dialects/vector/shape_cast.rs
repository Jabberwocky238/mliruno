use super::*;

#[mlir::op(
    "vector.shape_cast",
    format = "$source attr-dict `:` type($source) `to` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct ShapeCastOp {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'static>,
    pub result: Type<'static>,
}
