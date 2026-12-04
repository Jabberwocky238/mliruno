#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.matrix.transpose", format = "$matrix attr-dict `:` type($matrix) `into` type($res)", results(res), ods("rows" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "columns" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Vector], results = [K::Vector]))]
pub struct MatrixTransposeOp<'a> {
    #[slot(matrix_ty)]
    pub matrix: ValueId,
    #[attr(int = "i32")]
    pub rows: Attribute<'a>,
    #[attr(int = "i32")]
    pub columns: Attribute<'a>,
    pub matrix_ty: Type<'a>,
    pub res: Type<'a>,
}
