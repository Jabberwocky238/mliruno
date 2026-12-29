use super::*;

use mlircontext::Attr;

/// Base-2 logarithm (fast approximation)
#[mlir::op(
    "nvvm.log2",
    format = "$src attr-dict `:` type($src)",
    traits(BoolAttr(ftz), F32(src, res), Pure, SameOperandsAndResultType)
)]
pub struct Log2Op {
    pub src: ValueId,
    #[attr(default = "false")]
    pub ftz: Option<Attr>,
    #[dtype(is = f32)]
    pub res: Ty,
}
