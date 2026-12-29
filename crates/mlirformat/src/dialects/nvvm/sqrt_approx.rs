use super::*;

use mlircontext::Attr;

/// Square root (fast approximation)
#[mlir::op(
    "nvvm.sqrt.approx",
    format = "$src attr-dict `:` type($src)",
    traits(BoolAttr(ftz), F32(src, res), Pure, SameOperandsAndResultType)
)]
pub struct SqrtApproxOp {
    pub src: ValueId,
    #[attr(default = "false")]
    pub ftz: Option<Attr>,
    #[dtype(is = f32)]
    pub res: Ty,
}
