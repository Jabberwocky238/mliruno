use super::*;

#[mlir::op(
    "transform.num_associations",
    format = "$handle attr-dict `:` functional-type(operands, results)",
    results(num),
    traits(ParamProducerTransformOpTrait)
)]
pub struct NumAssociationsOp {
    #[slot(handle_ty)]
    pub handle: ValueId,
    pub handle_ty: Type<'static>,
    pub num: Type<'static>,
}
