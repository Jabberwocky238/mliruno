use super::*;

#[mlir::op(
    "vector.multi_reduction",
    format = "$kind `,` $source `,` $acc attr-dict $reduction_dims `:` type($source) `to` type($dest)",
    traits(Pure, AllTypesMatch(acc, dest), MultiReduction(source, reduction_dims, dest))
)]
pub struct MultiDimReductionOp {
    pub source: ValueId,
    pub acc: ValueId,
    #[attr(dialect = "vector.kind")]
    pub kind: Attribute<'static>,
    #[attr(dense = "i64")]
    pub reduction_dims: Attribute<'static>,
    pub dest: Ty,
}
