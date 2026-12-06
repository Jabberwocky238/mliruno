use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "vector.contract",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct ContractionOp {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    #[slot(acc_ty)]
    pub acc: ValueId,
    pub indexing_maps: Attribute<'static>,
    pub iterator_types: Attribute<'static>,
    #[attr(dialect = "vector.kind", default = "<add>")]
    pub kind: Option<Attribute<'static>>,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'static>>,
    pub lhs_ty: Type<'static>,
    pub rhs_ty: Type<'static>,
    pub acc_ty: Type<'static>,
    pub result: Type<'static>,
}
