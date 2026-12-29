use super::*;

use mlircontext::Attr;

#[mlir::op(
    "complex.constant",
    asm_name = "cst",
    format = "$value attr-dict `:` type($complex)",
    traits(Pure, ConstantLike, ArrayAttr(value), AnyComplex(complex), ComplexConstant(value, complex))
)]
pub struct ConstantOp {
    pub value: Attr,
    pub complex: Ty,
}
