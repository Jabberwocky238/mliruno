use super::*;

#[mlir::op(
    "llvm.intr.matrix.multiply",
    format = "$lhs `,` $rhs attr-dict `:` `(` type($lhs) `,` type($rhs) `)` `->` type($res)",
    traits(LLVM_AnyVector(lhs), LLVM_AnyVector(rhs), LLVM_AnyVector(res), I32Attr(lhs_rows), I32Attr(lhs_columns), I32Attr(rhs_columns))
)]
pub struct MatrixMultiplyOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(int = "i32")]
    pub lhs_rows: Attribute<'static>,
    #[attr(int = "i32")]
    pub lhs_columns: Attribute<'static>,
    #[attr(int = "i32")]
    pub rhs_columns: Attribute<'static>,
    pub res: Type<'static>,
}
