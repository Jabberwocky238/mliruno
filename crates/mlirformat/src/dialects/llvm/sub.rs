use super::*;

#[mlir::op(
    "llvm.sub",
    format = "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($res)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct SubOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "overflowFlags"]
    #[attr(default = "none", int = "i32")]
    pub overflow_flags: IntegerOverflowFlags,
    pub res: Ty,
}
