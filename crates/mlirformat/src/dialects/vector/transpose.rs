use super::*;

#[mlir::op(
    "vector.transpose",
    format = "$vector `,` $permutation attr-dict `:` type($vector) `to` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct TransposeOp {
    #[slot(vector_ty)]
    pub vector: ValueId,
    #[attr(dense = "i64")]
    pub permutation: Attribute<'static>,
    pub vector_ty: Type<'static>,
    pub result: Type<'static>,
}
