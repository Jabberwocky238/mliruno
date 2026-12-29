use super::*;

#[mlir::op(
    "llvm.add",
    format = "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($res)",
    traits(Pure, IsCommutative, SameOperandsAndResultType)
)]
pub struct AddOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "overflowFlags"]
    #[attr(default = "none", int = "i32")]
    pub overflow_flags: IntegerOverflowFlags,
    pub res: Ty,
}
