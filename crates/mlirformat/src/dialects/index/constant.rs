use super::*;

#[mlir::op(
    "index.constant",
    asm_names = names,
    format = "attr-dict $value",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ConstantLike)
)]
pub struct ConstantOp {
    #[attr(int = "index")]
    pub value: Attribute<'static>,
    #[dtype(is = index)]
    pub result: Type<'static>,
}

/// MLIR 的 `index::ConstantOp::getAsmResultNames`：`%idx<值>`
fn names(op: &ConstantOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    let v = match &op.value {
        Attribute::Int { lit, .. } => lit.trim().to_string(),
        _ => String::new(),
    };
    vec![Some(format!("idx{v}"))]
}
