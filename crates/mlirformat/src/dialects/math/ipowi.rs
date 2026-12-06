use super::*;

#[mlir::op(
    "math.ipowi",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct IPowIOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
