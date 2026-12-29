use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.intr.matrix.column.major.store",
    format = "$matrix `,` $data `,` `<` `stride` `=` $stride `>` attr-dict`:` type($matrix) `to` qualified(type($data)) `stride` type($stride)",
    traits(LLVM_AnyVector(matrix), LLVM_AnyPointer(data), AnySignlessInteger(stride), I1Attr(is_volatile), I32Attr(rows), I32Attr(columns))
)]
pub struct MatrixColumnMajorStoreOp {
    pub matrix: ValueId,
    pub data: ValueId,
    pub stride: ValueId,
    #[name = "isVolatile"]
    #[attr(int = "i1")]
    pub is_volatile: Attr,
    #[attr(int = "i32")]
    pub rows: Attr,
    #[attr(int = "i32")]
    pub columns: Attr,
}
