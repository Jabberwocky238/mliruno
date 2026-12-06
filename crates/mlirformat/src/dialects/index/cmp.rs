use super::*;

#[mlir::op("index.cmp", format = "$pred `(` $lhs `,` $rhs `)` attr-dict", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(lhs, rhs)))]
pub struct CmpOp {
    #[attr(dialect = "index<cmp_predicate")]
    pub pred: IndexCmpPredicate,
    #[dtype(is = index)]
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[dtype(is = i1)]
    pub result: Type<'static>,
}
