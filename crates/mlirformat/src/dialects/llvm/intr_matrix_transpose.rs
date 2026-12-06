use super::*;

#[mlir::op(
    "llvm.intr.matrix.transpose",
    format = "$matrix attr-dict `:` type($matrix) `into` type($res)",
    results(res)
)]
pub struct MatrixTransposeOp {
    #[slot(matrix_ty)]
    pub matrix: ValueId,
    #[attr(int = "i32")]
    pub rows: Attribute<'static>,
    #[attr(int = "i32")]
    pub columns: Attribute<'static>,
    pub matrix_ty: Type<'static>,
    pub res: Type<'static>,
}
