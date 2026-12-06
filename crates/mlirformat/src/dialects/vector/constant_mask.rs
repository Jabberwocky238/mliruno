use super::*;

#[mlir::op(
    "vector.constant_mask",
    format = "$mask_dim_sizes attr-dict `:` qualified(type($result))",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct ConstantMaskOp {
    #[attr(dense = "i64")]
    pub mask_dim_sizes: Attribute<'static>,
    pub result: Type<'static>,
}
