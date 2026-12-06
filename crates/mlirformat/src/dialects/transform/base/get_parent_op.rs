use super::*;

#[mlir::op(
    "transform.get_parent_op",
    format = "$target attr-dict `:` functional-type(operands, results)",
    results(parent),
    traits(NavigationTransformOpTrait)
)]
pub struct GetParentOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr]
    pub isolated_from_above: bool,
    #[attr]
    pub allow_empty_results: bool,
    pub op_name: Option<Attribute<'static>>,
    #[attr]
    pub deduplicate: bool,
    #[attr(int = "i64", default = "1")]
    pub nth_parent: Option<Attribute<'static>>,
    pub target_ty: Type<'static>,
    pub parent: Type<'static>,
}
