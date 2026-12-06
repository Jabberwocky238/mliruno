use super::*;

#[mlir::op(
    "arith.cmpf",
    format = "$predicate `,` $lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($lhs)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameTypeOperands, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct CmpF {
    pub predicate: CmpFPredicate,
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'static>>,
    #[dtype(i1 = lhs)]
    pub result: Type<'static>,
}
