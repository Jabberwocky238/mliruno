use super::*;

#[mlir::op(
    "transform.get_type",
    format = "(`elemental` $elemental^)? $value attr-dict `:`functional-type(operands, results)",
    results(type_param)
)]
pub struct GetTypeOp {
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr]
    pub elemental: bool,
    pub value_ty: Type<'static>,
    pub type_param: Type<'static>,
}
