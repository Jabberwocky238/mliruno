use super::*;

#[mlir::op(
    "arith.subi",
    format = "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($result)",
    traits(Pure, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable, NonZeroSignlessIntegerOrIndexLike(lhs, rhs, result), Elementwise)
)]
pub struct SubI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "overflowFlags"]
    #[attr(dialect = "arith.overflow", default = "<none>")]
    pub overflow_flags: OverflowFlags,
    pub result: Ty,
}
