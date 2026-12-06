use super::*;

#[mlir::op(
    "tensor.collapse_shape",
    asm_name = "collapsed",
    format = "$src $reassociation attr-dict `:` type($src) `into` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct CollapseShapeOp {
    pub src: ValueId,
    pub reassociation: Attribute<'static>,
    pub result: Type<'static>,
}
