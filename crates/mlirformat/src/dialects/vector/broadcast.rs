use super::*;

#[mlir::op(
    "vector.broadcast",
    format = "$source attr-dict `:` type($source) `to` type($vector)",
    results(vector),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct BroadcastOp {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'static>,
    pub vector: Type<'static>,
}
