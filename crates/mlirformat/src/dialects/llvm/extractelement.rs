use super::*;

#[mlir::op(
    "llvm.extractelement",
    format = "$vector `[` $position `:` type($position) `]` attr-dict `:` type($vector)",
    traits(Pure, LLVM_AnyVector(vector), AnySignlessInteger(position), LLVM_Type(res))
)]
pub struct ExtractElementOp {
    pub vector: ValueId,
    pub position: ValueId,
    #[dtype(map(vector, crate::Shaped::elem_of))]
    pub res: Ty,
}
