use super::*;

#[mlir::op(
    "llvm.intr.matrix.column.major.load",
    format = "$data `,` `<` `stride` `=` $stride `>` attr-dict`:` type($res) `from` qualified(type($data)) `stride` type($stride)",
    results(res)
)]
pub struct MatrixColumnMajorLoadOp {
    #[slot(data_ty)]
    pub data: ValueId,
    #[slot(stride_ty)]
    pub stride: ValueId,
    #[attr(name = "isVolatile", int = "i1")]
    pub is_volatile: Attribute<'static>,
    #[attr(int = "i32")]
    pub rows: Attribute<'static>,
    #[attr(int = "i32")]
    pub columns: Attribute<'static>,
    pub data_ty: Type<'static>,
    pub stride_ty: Type<'static>,
    pub res: Type<'static>,
}
