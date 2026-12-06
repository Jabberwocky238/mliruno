use super::*;

#[mlir::op(
    "vector.reduction",
    format = "$kind `,` $vector (`,` $acc^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($vector) `into` type($dest)",
    results(dest),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct ReductionOp {
    #[slot(vector_ty)]
    pub vector: ValueId,
    #[slot(dest)]
    pub acc: Vec<ValueId>,
    #[attr(dialect = "vector.kind")]
    pub kind: Attribute<'static>,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'static>>,
    pub vector_ty: Type<'static>,
    pub dest: Type<'static>,
}
