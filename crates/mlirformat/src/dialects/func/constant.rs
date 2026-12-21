use super::*;

#[mlir::op(
    "func.constant",
    asm_name = "f",
    format = "$value attr-dict `:` type($result)",
    traits(Pure, ConstantLike, FlatSymbolRefAttr(value), AnyType(result))
)]
pub struct Constant {
    pub value: Attribute<'static>,
    pub result: Ty,
}
