use super::*;

#[mlir::op("index.cmp", format = "$pred `(` $lhs `,` $rhs `)` attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect))]
pub struct CmpOp {
    #[attr(dialect = "index<cmp_predicate")]
    pub pred: IndexCmpPredicate,
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'static>,
    #[dtype(is = i1)]
    pub result: Type<'static>,
}
