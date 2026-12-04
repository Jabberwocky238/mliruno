#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.matrix.column.major.store", format = "$matrix `,` $data `,` `<` `stride` `=` $stride `>` attr-dict`:` type($matrix) `to` qualified(type($data)) `stride` type($stride)")]
pub struct MatrixColumnMajorStoreOp<'a> {
    #[slot(matrix_ty)]
    pub matrix: ValueId,
    #[slot(data_ty)]
    pub data: ValueId,
    #[slot(stride_ty)]
    pub stride: ValueId,
    #[attr(name = "isVolatile", int = "i1")]
    pub is_volatile: Attribute<'a>,
    #[attr(int = "i32")]
    pub rows: Attribute<'a>,
    #[attr(int = "i32")]
    pub columns: Attribute<'a>,
    pub matrix_ty: Type<'a>,
    pub data_ty: Type<'a>,
    pub stride_ty: Type<'a>,
}
