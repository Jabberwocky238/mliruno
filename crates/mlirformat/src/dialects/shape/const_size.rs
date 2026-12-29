use super::*;

use mlircontext::Attr;

/// Creates a constant of type `shape.size`
#[mlir::op(
    "shape.const_size",
    asm_names = names,
    format = "$value attr-dict",
    traits(Pure, ConstantLike, IndexAttr(value), AnyTypeOf<Shape_SizeType>(result))
)]
pub struct ConstSizeOp {
    #[attr(int = "index")]
    pub value: Attr,
    #[dtype(is = "!shape.size")]
    pub result: Ty,
}

/// MLIR 的 `ConstSizeOp::getAsmResultNames`：`%c<值>`
fn names(op: &ConstSizeOp, ssa: &mlircontext::StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    let v = ssa.cfg().interners().attr_data(op.value).as_i64().map_or_else(String::new, |i| alloc::format!("{i}"));
    alloc::vec![Some(alloc::format!("c{v}"))]
}
