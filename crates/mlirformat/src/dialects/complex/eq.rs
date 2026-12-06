use super::*;

#[mlir::op(
    "complex.eq",
    format = "$lhs `,` $rhs attr-dict `:` type($lhs)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, AllTypesMatch(lhs, rhs))
)]
pub struct EqualOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[dtype(is = i1)]
    pub result: Type<'static>,
}
