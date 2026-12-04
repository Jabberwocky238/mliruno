use super::*;

#[mlir::op("arith.cmpf", format = "$predicate `,` $lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($lhs)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameTypeOperands, Scalarizable, Tensorizable, Vectorizable), effects(), ods("predicate" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]) }, "fastmath" = C::Dialect("arith.fastmath")))]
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
