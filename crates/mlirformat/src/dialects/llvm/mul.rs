use super::*;

#[mlir::op(
    "llvm.mul",
    format = "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($res)",
    traits(Pure, IsCommutative, SameOperandsAndResultType)
)]
pub struct MulOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "overflowFlags"]
    #[attr(default = "none", int = "i32")]
    pub overflow_flags: IntegerOverflowFlags,
    pub res: Ty,
}
