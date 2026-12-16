use super::*;

#[mlir::op(
    "arith.constant",
    asm_names = names,
    format = "attr-dict $value",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, NoMemoryEffect, ConstantType(value, result))
)]
pub struct Constant {
    pub value: Attribute<'static>,
    #[dtype(of = value)]
    pub result: Type<'static>,
}

impl Constant {
    /// 标量整数（或 index）常量的值，按有符号放进 `i64`（放不下为 `None`）
    pub fn as_i64(&self) -> Option<i64> {
        i64::try_from(self.value.int_value()?).ok()
    }
}

/// MLIR 的 `arith::ConstantOp::getAsmResultNames`：`i1` 为 `%true` / `%false`，其它整数为 `%c<值>_<类型>`
/// （`index` 不带类型），其余为 `%cst`
fn names(op: &Constant, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    let name = match (&op.value, &op.result) {
        (Attribute::Bool(b), _) => String::from(if *b { "true" } else { "false" }),
        (a @ Attribute::Int { .. }, t @ Type::Integer { width: 1, .. }) => match a.int_at(t) {
            Some(v) => String::from(if v.bits() == 0 { "false" } else { "true" }),
            None => String::from("cst"),
        },
        (a @ Attribute::Int { .. }, t @ Type::Integer { .. }) => a.int_at(t).map_or_else(|| String::from("cst"), |v| format!("c{}_{t}", v.signed())),
        (a @ Attribute::Int { .. }, t @ Type::Index) => a.int_at(t).map_or_else(|| String::from("cst"), |v| format!("c{}", v.signed())),
        _ => String::from("cst"),
    };
    vec![Some(name)]
}

impl crate::ConstantLike<'_> for Constant {
    fn value(&self) -> &Attribute<'static> {
        &self.value
    }
}
