use super::*;

#[mlir::op("arith.cmpf", format = "$predicate `,` $lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($lhs)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameTypeOperands, Scalarizable, Tensorizable, Vectorizable), effects())]
pub struct CmpF<'a> {
    pub predicate: CmpFPredicate,
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
    #[dtype(i1 = ty)]
    pub result: Type<'a>,
}
