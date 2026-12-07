use super::*;

#[mlir::op(
    "index.or",
    format = "$lhs `,` $rhs attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, NoMemoryEffect, AllTypesMatch(lhs, rhs))
)]
pub struct OrOp {
    #[dtype(is = index)]
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
