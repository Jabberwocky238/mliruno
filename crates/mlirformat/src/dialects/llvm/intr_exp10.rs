use super::*;

#[mlir::op(
    "llvm.intr.exp10",
    format = "`(` $in `)` attr-dict `:` functional-type($in, $res)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct Exp10Op {
    #[name = "in"]
    pub in_: ValueId,
    #[name = "fastmathFlags"]
    #[attr(default = "none")]
    pub fastmath_flags: Option<FastmathFlags>,
    pub res: Ty,
}
