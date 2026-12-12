use super::*;

#[mlir::op(
    "vector.reduction",
    format = "$kind `,` $vector (`,` $acc^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($vector) `into` type($dest)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, AllTypesMatch(acc, dest), NoMemoryEffect, Reduction(vector, kind, dest))
)]
pub struct ReductionOp {
    pub vector: ValueId,
    pub acc: Vec<ValueId>,
    #[attr(dialect = "vector.kind")]
    pub kind: Attribute<'static>,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'static>>,
    pub dest: Type<'static>,
}
