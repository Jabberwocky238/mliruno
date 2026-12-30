use super::*;

use mlircontext::Attr;

#[mlir::op(
    "complex.constant",
    format = "$value attr-dict `:` type($complex)",
    traits(Pure, ConstantLike, ArrayAttr(value), AnyComplex(complex), ComplexConstant(value, complex))
)]
pub struct ConstantOp {
    pub value: Attr,
    pub complex: Ty,
}

impl ConstantOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("cst".into())]);
}
