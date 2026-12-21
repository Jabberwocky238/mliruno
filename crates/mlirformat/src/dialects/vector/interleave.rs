use super::*;

#[mlir::op(
    "vector.interleave",
    format = "$lhs `,` $rhs attr-dict `:` type($lhs) `->` type($result)",
    traits(Pure, AllTypesMatch(lhs, rhs))
)]
pub struct InterleaveOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}
