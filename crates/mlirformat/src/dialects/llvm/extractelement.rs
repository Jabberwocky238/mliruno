use super::*;

#[mlir::op(
    "llvm.extractelement",
    format = "$vector `[` $position `:` type($position) `]` attr-dict `:` type($vector)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_AnyVector(vector), AnySignlessInteger(position), LLVM_Type(res))
)]
pub struct ExtractElementOp {
    pub vector: ValueId,
    pub position: ValueId,
    #[dtype(el = vector)]
    pub res: Type<'static>,
}
