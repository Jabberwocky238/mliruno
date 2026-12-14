use super::*;

#[mlir::op(
    "transform.structured.match",
    format = "(`ops` `{` $ops^ `}`)? (`interface` `{` $interface^ `}`)? (`attributes` $op_attrs^)? (`filter_result_type` `=` $filter_result_type^)? (`filter_operand_types` `=` $filter_operand_types^)? `in` $target attr-dict `:` functional-type($target, results)",
    traits(TransformOpInterface, NavigationTransformOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(results))
)]
pub struct MatchOp {
    pub target: ValueId,
    pub ops: Option<Attribute<'static>>,
    pub interface: Option<MatchInterfaceEnum>,
    pub op_attrs: Option<Attribute<'static>>,
    pub filter_result_type: Option<Attribute<'static>>,
    pub filter_operand_types: Option<Attribute<'static>>,
    pub results: Type<'static>,
}
