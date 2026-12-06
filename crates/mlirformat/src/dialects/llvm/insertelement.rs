use super::*;

#[mlir::op(
    "llvm.insertelement",
    format = "$value `,` $vector `[` $position `:` type($position) `]` attr-dict `:` type($vector)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct InsertElementOp {
    #[slot(res)]
    pub vector: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(position_ty)]
    pub position: ValueId,
    #[dtype(el = res)]
    pub value_ty: Type<'static>,
    pub position_ty: Type<'static>,
    pub res: Type<'static>,
}
