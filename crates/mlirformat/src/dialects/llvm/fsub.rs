use super::*;

#[mlir::op(
    "llvm.fsub",
    format = "$lhs `,` $rhs attr-dict `:` type($res)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct FSubOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "fastmathFlags"]
    #[attr(default = "none")]
    pub fastmath_flags: Option<FastmathFlags>,
    pub res: Ty,
}
