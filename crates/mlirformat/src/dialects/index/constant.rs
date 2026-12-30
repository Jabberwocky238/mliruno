use super::*;

use mlircontext::Attr;

use crate::ApInt;

#[mlir::op(
    "index.constant",
    format = "attr-dict $value",
    traits(Pure, ConstantLike, IndexAttr(value), Index(result))
)]
pub struct ConstantOp {
    #[attr(int = "index")]
    pub value: Attr,
    #[dtype(is = index)]
    pub result: Ty,
}

impl ConstantOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(names);
}

/// MLIR 的 `index::ConstantOp::getAsmResultNames`：`%idx<值>`
fn names(op: &ConstantOp, ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    let ctx = ssa.ctx();
    let v = match ctx.attr_data(op.value) {
        AttrData::Int { .. } | AttrData::WideInt { .. } => ApInt::of_attr(ctx, op.value, Ty::INDEX).map_or_else(String::new, |v| v.signed().to_string()),
        _ => String::new(),
    };
    vec![Some(format!("idx{v}"))]
}

impl crate::ConstantLike for ConstantOp {
    fn value(&self) -> Attr {
        self.value
    }
}
