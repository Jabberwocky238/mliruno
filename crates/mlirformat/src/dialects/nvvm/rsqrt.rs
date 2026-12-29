use super::*;

use mlircontext::Attr;

/// Reciprocal square root (fast approximation)
#[mlir::op(
    "nvvm.rsqrt",
    format = "$src attr-dict `:` type($src)",
    traits(BoolAttr(ftz), AnyTypeOf<(F32, F64)>(src, res), Pure, SameOperandsAndResultType)
)]
pub struct RsqrtOp {
    pub src: ValueId,
    #[attr(default = "false")]
    pub ftz: Option<Attr>,
    pub res: Ty,
}
