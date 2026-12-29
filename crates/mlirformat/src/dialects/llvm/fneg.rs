use super::*;

#[mlir::op(
    "llvm.fneg",
    format = "$operand attr-dict `:` type($res)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct FNegOp {
    pub operand: ValueId,
    #[name = "fastmathFlags"]
    #[attr(default = "none")]
    pub fastmath_flags: Option<FastmathFlags>,
    pub res: Ty,
}
