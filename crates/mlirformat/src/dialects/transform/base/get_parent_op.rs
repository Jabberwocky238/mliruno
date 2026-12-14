use super::*;

#[mlir::op(
    "transform.get_parent_op",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(NavigationTransformOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(parent))
)]
pub struct GetParentOp {
    pub target: ValueId,
    pub isolated_from_above: bool,
    pub allow_empty_results: bool,
    pub op_name: Option<Attribute<'static>>,
    pub deduplicate: bool,
    #[attr(int = "i64", default = "1")]
    pub nth_parent: Option<Attribute<'static>>,
    pub parent: Type<'static>,
}
