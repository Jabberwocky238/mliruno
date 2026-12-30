use super::*;

use mlircontext::Attr;

#[mlir::op(
    "func.constant",
    format = "$value attr-dict `:` type($result)",
    traits(Pure, ConstantLike, FlatSymbolRefAttr(value), AnyType(result))
)]
pub struct Constant {
    pub value: Attr,
    pub result: Ty,
}

impl Constant {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("f".into())]);
}
