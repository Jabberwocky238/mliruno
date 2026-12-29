use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.loop.peel",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, TransformHandleTypeInterface(peeled_loop), TransformHandleTypeInterface(remainder_loop), BoolAttr(peel_front), BoolAttr(fail_if_already_divisible))
)]
pub struct LoopPeelOp {
    pub target: ValueId,
    #[attr(default = "false")]
    pub peel_front: Option<Attr>,
    #[attr(default = "false")]
    pub fail_if_already_divisible: Option<Attr>,
    pub peeled_loop: Ty,
    pub remainder_loop: Ty,
}
