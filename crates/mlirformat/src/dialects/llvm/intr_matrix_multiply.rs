#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.matrix.multiply", format = "$lhs `,` $rhs attr-dict `:` `(` type($lhs) `,` type($rhs) `)` `->` type($res)", results(res), ods("lhs_rows" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "lhs_columns" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "rhs_columns" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Vector, K::Vector], results = [K::Vector]))]
pub struct MatrixMultiplyOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    #[attr(int = "i32")]
    pub lhs_rows: Attribute<'a>,
    #[attr(int = "i32")]
    pub lhs_columns: Attribute<'a>,
    #[attr(int = "i32")]
    pub rhs_columns: Attribute<'a>,
    pub lhs_ty: Type<'a>,
    pub rhs_ty: Type<'a>,
    pub res: Type<'a>,
}
