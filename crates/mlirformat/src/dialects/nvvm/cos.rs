use super::*;

use mlircontext::Attr;

/// Cosine (fast approximation)
#[mlir::op(
    "nvvm.cos",
    format = "$src attr-dict `:` type($src)",
    traits(BoolAttr(ftz), F32(src, res), Pure, SameOperandsAndResultType)
)]
pub struct CosOp {
    pub src: ValueId,
    #[attr(default = "false")]
    pub ftz: Option<Attr>,
    #[dtype(is = f32)]
    pub res: Ty,
}
