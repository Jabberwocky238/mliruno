use super::*;

#[mlir::op(
    "transform.xegpu.get_load_op",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, NavigationTransformOpTrait, TransformValueHandleTypeInterface(target), TransformHandleTypeInterface(load_nd_handle))
)]
pub struct GetLoadOp {
    pub target: ValueId,
    #[name = "loadNdHandle"]
    pub load_nd_handle: Type<'static>,
}
