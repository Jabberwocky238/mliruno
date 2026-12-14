use super::*;

#[mlir::op(
    "transform.get_consumers_of_result",
    format = "$target `[` $result_number `]` attr-dict `:` functional-type(operands, results)",
    traits(NavigationTransformOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(consumers))
)]
pub struct GetConsumersOfResult {
    pub target: ValueId,
    #[attr(int = "i64")]
    pub result_number: Attribute<'static>,
    pub consumers: Type<'static>,
}
