use mlircontext::{Attr, Context, Ty};
use mlirformat::mlir;

/// 常量（trait 位 `ConstantLike`；它的值由测试登记的折叠给出）
#[mlir::op(
    "test.constant",
    format = "attr-dict $value",
    traits(Pure, ConstantLike)
)]
pub struct Constant {
    pub value: Attr,
    #[dtype(map(value, own_type))]
    pub result: Ty,
}

/// 属性自带的类型
fn own_type(v: Attr, ctx: &Context) -> Ty {
    ctx.attr_data(v).own_type().unwrap_or_default()
}
