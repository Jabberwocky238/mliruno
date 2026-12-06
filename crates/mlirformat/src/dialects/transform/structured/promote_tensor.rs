use super::*;

#[mlir::op(
    "transform.structured.promote_tensor",
    format = "(`to` $memory_space^)? $tensor attr-dict `:` type($tensor)",
    results(promoted),
    traits(SameOperandsAndResultType)
)]
pub struct PromoteTensorOp {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    pub memory_space: Option<Attribute<'static>>,
    pub tensor_ty: Type<'static>,
    #[dtype(eq = tensor_ty)]
    pub promoted: Type<'static>,
}
