use super::*;

#[mlir::op(
    "vector.transpose",
    format = "$vector `,` $permutation attr-dict `:` type($vector) `to` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, Transpose(vector, permutation, result))
)]
pub struct TransposeOp {
    pub vector: ValueId,
    #[attr(dense = "i64")]
    pub permutation: Attribute<'static>,
    pub result: Type<'static>,
}
