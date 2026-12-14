use super::*;

#[mlir::op(
    "llvm.intr.matrix.column.major.load",
    format = "$data `,` `<` `stride` `=` $stride `>` attr-dict`:` type($res) `from` qualified(type($data)) `stride` type($stride)",
    traits(LLVM_AnyPointer(data), AnySignlessInteger(stride), LLVM_AnyVector(res), I1Attr(is_volatile), I32Attr(rows), I32Attr(columns))
)]
pub struct MatrixColumnMajorLoadOp {
    pub data: ValueId,
    pub stride: ValueId,
    #[name = "isVolatile"]
    #[attr(int = "i1")]
    pub is_volatile: Attribute<'static>,
    #[attr(int = "i32")]
    pub rows: Attribute<'static>,
    #[attr(int = "i32")]
    pub columns: Attribute<'static>,
    pub res: Type<'static>,
}
