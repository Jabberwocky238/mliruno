use super::*;

use mlircontext::Attr;

#[mlir::op(
    "index.bool.constant",
    asm_names = names,
    format = "attr-dict $value",
    traits(Pure, ConstantLike, BoolAttr(value), I1(result))
)]
pub struct BoolConstantOp {
    pub value: Attr,
    #[dtype(is = i1)]
    pub result: Ty,
}

/// MLIR 的 `index::BoolConstantOp::getAsmResultNames`：`%true` / `%false`
fn names(op: &BoolConstantOp, ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    vec![Some(String::from(if matches!(ssa.cfg().interners().attr_data(op.value), AttrData::Bool(true)) { "true" } else { "false" }))]
}

impl crate::ConstantLike for BoolConstantOp {
    fn value(&self) -> Attr {
        self.value
    }
}
