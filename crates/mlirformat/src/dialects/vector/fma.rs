use super::*;

#[mlir::op(
    "vector.fma",
    format = "$lhs `,` $rhs `,` $acc attr-dict `:` type($lhs)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, Scalarizable, Tensorizable, Vectorizable, AllTypesMatch(lhs, rhs, acc, result))
)]
pub struct FMAOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub acc: ValueId,
    pub result: Type<'static>,
}
