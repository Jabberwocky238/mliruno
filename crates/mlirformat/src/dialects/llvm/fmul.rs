use super::*;

#[mlir::op(
    "llvm.fmul",
    format = "$lhs `,` $rhs attr-dict `:` type($res)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct FMulOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "fastmathFlags"]
    #[attr(default = "none")]
    pub fastmath_flags: Option<FastmathFlags>,
    pub res: Ty,
}
