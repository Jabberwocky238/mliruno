use super::*;

#[mlir::op(
    "transform.get_consumers_of_result",
    format = "$target `[` $result_number `]` attr-dict `:` functional-type(operands, results)",
    results(consumers),
    traits(NavigationTransformOpTrait)
)]
pub struct GetConsumersOfResult {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64")]
    pub result_number: Attribute<'static>,
    pub target_ty: Type<'static>,
    pub consumers: Type<'static>,
}
