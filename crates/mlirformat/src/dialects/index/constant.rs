use super::*;

use mlircontext::Attr;

use crate::ApInt;

#[mlir::op(
    "index.constant",
    asm_names = names,
    format = "attr-dict $value",
    traits(Pure, ConstantLike, IndexAttr(value), Index(result))
)]
pub struct ConstantOp {
    #[attr(int = "index")]
    pub value: Attr,
    #[dtype(is = index)]
    pub result: Ty,
}

/// MLIR 的 `index::ConstantOp::getAsmResultNames`：`%idx<值>`
fn names(op: &ConstantOp, ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    let itn = ssa.cfg().interners();
    let v = match itn.attr_data(op.value) {
        AttrData::Int { .. } | AttrData::WideInt { .. } => ApInt::of_attr(itn, op.value, Ty::INDEX).map_or_else(String::new, |v| v.signed().to_string()),
        _ => String::new(),
    };
    vec![Some(format!("idx{v}"))]
}

impl crate::ConstantLike for ConstantOp {
    fn value(&self) -> Attr {
        self.value
    }
}
