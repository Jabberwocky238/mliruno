use super::*;

#[mlir::op(
    "index.shrs",
    format = "$lhs `,` $rhs attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(lhs, rhs))
)]
pub struct ShrSOp {
    #[dtype(is = index)]
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
