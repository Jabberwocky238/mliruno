use super::*;

/// Creates a constant of type `shape.size`
#[mlir::op(
    "shape.const_size",
    asm_names = names,
    format = "$value attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, NoMemoryEffect, IndexAttr(value), AnyTypeOf<Shape_SizeType>(result))
)]
pub struct ConstSizeOp {
    #[attr(int = "index")]
    pub value: Attribute<'static>,
    #[dtype(is = "!shape.size")]
    pub result: Type<'static>,
}

/// MLIR 的 `ConstSizeOp::getAsmResultNames`：`%c<值>`
fn names(op: &ConstSizeOp, _: &crate::SsaCfg<'_>) -> Vec<Option<String>> {
    let v = op.value.int_value().map_or_else(String::new, |i| alloc::format!("{i}"));
    alloc::vec![Some(alloc::format!("c{v}"))]
}
