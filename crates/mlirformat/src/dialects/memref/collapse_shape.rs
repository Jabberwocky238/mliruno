use super::*;

#[mlir::op(
    "memref.collapse_shape",
    asm_name = "collapse_shape",
    format = "$src $reassociation attr-dict `:` type($src) `into` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, CollapseShape(src, reassociation, result))
)]
pub struct CollapseShapeOp {
    pub src: ValueId,
    pub reassociation: Attribute<'static>,
    pub result: Type<'static>,
}
