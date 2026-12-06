use super::*;

#[mlir::op(
    "tensor.collapse_shape",
    asm_name = "collapsed",
    format = "$src $reassociation attr-dict `:` type($src) `into` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct CollapseShapeOp {
    #[slot(src_ty)]
    pub src: ValueId,
    pub reassociation: Attribute<'static>,
    pub src_ty: Type<'static>,
    pub result: Type<'static>,
}
