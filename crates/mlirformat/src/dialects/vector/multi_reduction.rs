use super::*;

#[mlir::op(
    "vector.multi_reduction",
    format = "$kind `,` $source `,` $acc attr-dict $reduction_dims `:` type($source) `to` type($dest)",
    results(dest),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct MultiDimReductionOp {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(dest)]
    pub acc: ValueId,
    #[attr(dialect = "vector.kind")]
    pub kind: Attribute<'static>,
    #[attr(dense = "i64")]
    pub reduction_dims: Attribute<'static>,
    pub source_ty: Type<'static>,
    pub dest: Type<'static>,
}
