use super::*;

#[mlir::op(
    "llvm.shl",
    format = "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($res)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct ShlOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "overflowFlags"]
    #[attr(default = "none", int = "i32")]
    pub overflow_flags: IntegerOverflowFlags,
    pub res: Ty,
}
