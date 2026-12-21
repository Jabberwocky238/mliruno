use super::*;

#[mlir::op(
    "math.ipowi",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(Pure, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct IPowIOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}
