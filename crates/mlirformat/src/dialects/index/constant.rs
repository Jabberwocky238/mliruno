use super::*;

#[mlir::op(
    "index.constant",
    asm_names = names,
    format = "attr-dict $value",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ConstantLike, IndexAttr(value), Index(result))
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
        a @ Attribute::Int { .. } => a.int_at(&mlircontext::Type::Index).map_or_else(String::new, |v| v.signed().to_string()),
        _ => String::new(),
    };
    vec![Some(format!("idx{v}"))]
}

impl crate::ConstantLike<'_> for ConstantOp {
    fn value(&self) -> &Attribute<'static> {
        &self.value
    }
}
