use super::*;

#[mlir::op(
    "llvm.insertelement",
    format = "$value `,` $vector `[` $position `:` type($position) `]` attr-dict `:` type($vector)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, AllTypesMatch(vector, res), NoMemoryEffect)
)]
pub struct InsertElementOp {
    pub vector: ValueId,
    #[dtype(el = res)]
    pub value: ValueId,
    pub position: ValueId,
    pub res: Type<'static>,
}
