use super::*;

#[mlir::op(
    "arith.constant",
    asm_names = names,
    format = "attr-dict $value",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, NoMemoryEffect)
)]
pub struct Constant {
    pub value: Attribute<'static>,
    #[dtype(of = value)]
    pub result: Type<'static>,
}

/// MLIR 的 `arith::ConstantOp::getAsmResultNames`：`i1` 为 `%true` / `%false`，其它整数为 `%c<值>_<类型>`
/// （`index` 不带类型），其余为 `%cst`
fn names(op: &Constant, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    let name = match (&op.value, &op.result) {
        (Attribute::Bool(b), _) => String::from(if *b { "true" } else { "false" }),
        (Attribute::Int { lit, .. }, Type::Integer { width: 1, .. }) => String::from(if lit.trim() == "0" || lit.trim() == "false" { "false" } else { "true" }),
        (Attribute::Int { lit, .. }, t @ Type::Integer { .. }) => format!("c{}_{t}", lit.trim()),
        (Attribute::Int { lit, .. }, Type::Index) => format!("c{}", lit.trim()),
        _ => String::from("cst"),
    };
    vec![Some(name)]
}
