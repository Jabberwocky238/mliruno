use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.loop.outline",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformHandleTypeInterface(function), TransformHandleTypeInterface(call), StrAttr(func_name))
)]
pub struct LoopOutlineOp {
    pub target: ValueId,
    pub func_name: Attr,
    pub function: Ty,
    pub call: Ty,
}
