use mlircontext::{Attr, Ty};
use mlirformat::mlir;

/// 常量（trait 位 `ConstantLike`；它的值由测试登记的折叠给出）
#[mlir::op(
    "test.constant",
    format = "attr-dict $value",
    traits(Pure, ConstantLike)
)]
pub struct Constant {
    pub value: Attr,
    #[dtype(of = value)]
    pub result: Ty,
}
