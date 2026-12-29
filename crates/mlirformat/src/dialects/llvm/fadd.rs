use super::*;

#[mlir::op(
    "llvm.fadd",
    format = "$lhs `,` $rhs attr-dict `:` type($res)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct FAddOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "fastmathFlags"]
    #[attr(default = "none")]
    pub fastmath_flags: Option<FastmathFlags>,
    pub res: Ty,
}
