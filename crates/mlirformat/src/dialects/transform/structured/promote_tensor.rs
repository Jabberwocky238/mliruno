use super::*;

#[mlir::op(
    "transform.structured.promote_tensor",
    format = "(`to` $memory_space^)? $tensor attr-dict `:` type($tensor)",
    traits(TransformOpInterface, SameOperandsAndResultType)
)]
pub struct PromoteTensorOp {
    pub tensor: ValueId,
    pub memory_space: Option<Attribute<'static>>,
    #[dtype(eq = tensor)]
    pub promoted: Type<'static>,
}
