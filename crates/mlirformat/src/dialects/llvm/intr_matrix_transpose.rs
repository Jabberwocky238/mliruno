use super::*;

#[mlir::op(
    "llvm.intr.matrix.transpose",
    format = "$matrix attr-dict `:` type($matrix) `into` type($res)",
    traits(LLVM_AnyVector(matrix), LLVM_AnyVector(res), I32Attr(rows), I32Attr(columns))
)]
pub struct MatrixTransposeOp {
    pub matrix: ValueId,
    #[attr(int = "i32")]
    pub rows: Attribute<'static>,
    #[attr(int = "i32")]
    pub columns: Attribute<'static>,
    pub res: Type<'static>,
}
