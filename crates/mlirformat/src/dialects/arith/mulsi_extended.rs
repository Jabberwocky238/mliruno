use super::*;

#[mlir::op(
    "arith.mulsi_extended",
    format = "$lhs `,` $rhs attr-dict `:` type($lhs)",
    results(
        low,
        high
    ),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, NoMemoryEffect, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct MulSIExtended {
    #[slot(low)]
    pub lhs: ValueId,
    #[slot(low)]
    pub rhs: ValueId,
    pub low: Type<'static>,
    #[dtype(eq = low)]
    pub high: Type<'static>,
}
