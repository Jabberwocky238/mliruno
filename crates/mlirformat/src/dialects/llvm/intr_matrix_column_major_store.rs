use super::*;

#[mlir::op(
    "llvm.intr.matrix.column.major.store",
    format = "$matrix `,` $data `,` `<` `stride` `=` $stride `>` attr-dict`:` type($matrix) `to` qualified(type($data)) `stride` type($stride)"
)]
pub struct MatrixColumnMajorStoreOp {
    #[slot(matrix_ty)]
    pub matrix: ValueId,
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
    pub matrix_ty: Type<'static>,
    pub data_ty: Type<'static>,
    pub stride_ty: Type<'static>,
}
