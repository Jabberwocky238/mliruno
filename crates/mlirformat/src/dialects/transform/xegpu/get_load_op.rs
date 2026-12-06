use super::*;

#[mlir::op(
    "transform.xegpu.get_load_op",
    format = "$target attr-dict `:` functional-type(operands, results)",
    results(load_nd_handle),
    traits(NavigationTransformOpTrait)
)]
pub struct GetLoadOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
    #[dtype(name = "loadNdHandle")]
    pub load_nd_handle: Type<'static>,
}
