use super::*;

#[mlir::op(
    "transform.get_producer_of_operand",
    format = "$target `[` $operand_number `]` attr-dict `:` functional-type(operands, results)",
    results(producer),
    traits(NavigationTransformOpTrait)
)]
pub struct GetProducerOfOperand {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64")]
    pub operand_number: Attribute<'static>,
    pub target_ty: Type<'static>,
    pub producer: Type<'static>,
}
