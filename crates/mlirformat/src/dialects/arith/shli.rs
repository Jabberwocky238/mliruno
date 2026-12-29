use super::*;

#[mlir::op(
    "arith.shli",
    format = "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($result)",
    traits(Pure, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable, NonZeroSignlessIntegerOrIndexLike(lhs, rhs, result), Elementwise)
)]
pub struct ShLI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "overflowFlags"]
    #[attr(default = "none")]
    pub overflow_flags: IntegerOverflowFlags,
    pub result: Ty,
}
