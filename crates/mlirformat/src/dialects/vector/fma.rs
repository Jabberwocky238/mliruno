use super::*;

#[mlir::op(
    "vector.fma",
    format = "$lhs `,` $rhs `,` $acc attr-dict `:` type($lhs)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct FMAOp {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[slot(result)]
    pub acc: ValueId,
    pub result: Type<'static>,
}
