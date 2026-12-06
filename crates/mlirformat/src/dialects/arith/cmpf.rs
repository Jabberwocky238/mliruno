use super::*;

#[mlir::op(
    "arith.cmpf",
    format = "$predicate `,` $lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($lhs)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameTypeOperands, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct CmpF {
    pub predicate: CmpFPredicate,
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'static>>,
    pub ty: Type<'static>,
    #[dtype(i1 = ty)]
    pub result: Type<'static>,
}
