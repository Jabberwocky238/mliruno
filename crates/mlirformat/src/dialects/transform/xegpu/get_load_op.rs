use super::*;

#[mlir::op(
    "transform.xegpu.get_load_op",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(NavigationTransformOpTrait)
)]
pub struct GetLoadOp {
    pub target: ValueId,
    #[name = "loadNdHandle"]
    #[dtype]
    pub load_nd_handle: Type<'static>,
}
