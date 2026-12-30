use super::*;

use mlircontext::{Attr, Context};

use crate::ApInt;

#[mlir::op(
    "arith.constant",
    format = "attr-dict $value",
    traits(Pure, ConstantLike, ConstantType(value, result))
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

impl Constant {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(names);
}

impl Constant {
    /// 标量整数（或 index）常量的值，按有符号放进 `i64`（放不下为 `None`）
    pub fn as_i64(&self, ctx: &Context) -> Option<i64> {
        ctx.attr_data(self.value).as_i64()
    }
}

/// MLIR 的 `arith::ConstantOp::getAsmResultNames`：`i1` 为 `%true` / `%false`，其它整数为 `%c<值>_<类型>`
/// （`index` 不带类型），其余为 `%cst`
fn names(op: &Constant, ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    let ctx = ssa.ctx();
    let name = match ctx.attr_data(op.value) {
        AttrData::Bool(b) => Some(String::from(if *b { "true" } else { "false" })),
        AttrData::Int { .. } | AttrData::WideInt { .. } => ApInt::of_attr(ctx, op.value, op.result).and_then(|v| match ctx.ty_data(op.result) {
            TypeData::Integer { width: 1, .. } => Some(String::from(if v.bits() == 0 { "false" } else { "true" })),
            TypeData::Integer { .. } => Some(format!("c{}_{}", v.signed(), Printer::ty(ctx, op.result))),
            TypeData::Index => Some(format!("c{}", v.signed())),
            _ => None,
        }),
        _ => None,
    };
    vec![Some(name.unwrap_or_else(|| String::from("cst")))]
}

impl crate::ConstantLike for Constant {
    fn value(&self) -> Attr {
        self.value
    }
}
