use super::*;

#[mlir::op(
    "llvm.intr.matrix.multiply",
    format = "$lhs `,` $rhs attr-dict `:` `(` type($lhs) `,` type($rhs) `)` `->` type($res)",
    results(res)
)]
pub struct MatrixMultiplyOp {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    #[attr(int = "i32")]
    pub lhs_rows: Attribute<'static>,
    #[attr(int = "i32")]
    pub lhs_columns: Attribute<'static>,
    #[attr(int = "i32")]
    pub rhs_columns: Attribute<'static>,
    pub lhs_ty: Type<'static>,
    pub rhs_ty: Type<'static>,
    pub res: Type<'static>,
}
