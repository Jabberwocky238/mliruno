use super::*;

#[mlir::op(
    "index.bool.constant",
    asm_names = names,
    format = "attr-dict $value",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ConstantLike, BoolAttr(value), I1(result))
)]
pub struct BoolConstantOp {
    pub value: Attribute<'static>,
    #[dtype(is = i1)]
    pub result: Type<'static>,
}

/// MLIR 的 `index::BoolConstantOp::getAsmResultNames`：`%true` / `%false`
fn names(op: &BoolConstantOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    vec![Some(String::from(if op.value == Attribute::Bool(true) { "true" } else { "false" }))]
}

impl crate::ConstantLike<'_> for BoolConstantOp {
    fn value(&self) -> &Attribute<'static> {
        &self.value
    }
}
