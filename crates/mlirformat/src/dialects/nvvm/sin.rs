use super::*;

use mlircontext::Attr;

/// Sine (fast approximation)
#[mlir::op(
    "nvvm.sin",
    format = "$src attr-dict `:` type($src)",
    traits(BoolAttr(ftz), F32(src, res), Pure, SameOperandsAndResultType)
)]
pub struct SinOp {
    pub src: ValueId,
    #[attr(default = "false")]
    pub ftz: Option<Attr>,
    #[dtype(is = f32)]
    pub res: Ty,
}
