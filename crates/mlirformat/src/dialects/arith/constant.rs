use super::*;

use mlircontext::{Attr, Interners};

use crate::ApInt;

#[mlir::op(
    "arith.constant",
    asm_names = names,
    format = "attr-dict $value",
    traits(Pure, ConstantLike, ConstantType(value, result))
)]
pub struct Constant {
    pub value: Attr,
    #[dtype(of = value)]
    pub result: Ty,
}

impl Constant {
    /// 标量整数（或 index）常量的值，按有符号放进 `i64`（放不下为 `None`）
    pub fn as_i64(&self, itn: &Interners) -> Option<i64> {
        itn.attr_data(self.value).as_i64()
    }
}

/// MLIR 的 `arith::ConstantOp::getAsmResultNames`：`i1` 为 `%true` / `%false`，其它整数为 `%c<值>_<类型>`
/// （`index` 不带类型），其余为 `%cst`
fn names(op: &Constant, ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    let itn = ssa.cfg().interners();
    let name = match itn.attr_data(op.value) {
        AttrData::Bool(b) => Some(String::from(if *b { "true" } else { "false" })),
        AttrData::Int { .. } | AttrData::WideInt { .. } => ApInt::of_attr(itn, op.value, op.result).and_then(|v| match itn.ty_data(op.result) {
            TypeData::Integer { width: 1, .. } => Some(String::from(if v.bits() == 0 { "false" } else { "true" })),
            TypeData::Integer { .. } => Some(format!("c{}_{}", v.signed(), Printer::type_text(itn, op.result))),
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
