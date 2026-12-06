use super::*;

#[mlir::op(
    "arith.cmpi",
    format = "$predicate `,` $lhs `,` $rhs attr-dict `:` type($lhs)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameTypeOperands, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct CmpI {
    pub predicate: CmpIPredicate,
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[dtype(i1 = lhs)]
    pub result: Type<'static>,
}
