use super::*;

#[mlir::op(
    "llvm.extractelement",
    format = "$vector `[` $position `:` type($position) `]` attr-dict `:` type($vector)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct ExtractElementOp {
    #[slot(vector_ty)]
    pub vector: ValueId,
    #[slot(position_ty)]
    pub position: ValueId,
    pub vector_ty: Type<'static>,
    pub position_ty: Type<'static>,
    #[dtype(el = vector_ty)]
    pub res: Type<'static>,
}
