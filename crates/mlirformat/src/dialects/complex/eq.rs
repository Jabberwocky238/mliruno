use super::*;

#[mlir::op(
    "complex.eq",
    format = "$lhs `,` $rhs attr-dict `:` type($lhs)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect)
)]
pub struct EqualOp {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    pub ty: Type<'static>,
    #[dtype(is = i1)]
    pub result: Type<'static>,
}
