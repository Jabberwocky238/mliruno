use super::*;

#[mlir::op(
    "transform.get_producer_of_operand",
    format = "$target `[` $operand_number `]` attr-dict `:` functional-type(operands, results)",
    traits(NavigationTransformOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(producer))
)]
pub struct GetProducerOfOperand {
    pub target: ValueId,
    #[attr(int = "i64")]
    pub operand_number: Attribute<'static>,
    pub producer: Type<'static>,
}
