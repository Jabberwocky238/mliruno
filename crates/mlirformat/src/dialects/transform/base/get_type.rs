use super::*;

#[mlir::op(
    "transform.get_type",
    format = "(`elemental` $elemental^)? $value attr-dict `:`functional-type(operands, results)",
)]
pub struct GetTypeOp {
    pub value: ValueId,
    #[attr]
    pub elemental: bool,
    pub type_param: Type<'static>,
}
