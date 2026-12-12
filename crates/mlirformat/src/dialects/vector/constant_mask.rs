use super::*;

#[mlir::op(
    "vector.constant_mask",
    format = "$mask_dim_sizes attr-dict `:` qualified(type($result))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ConstantMask(mask_dim_sizes, result))
)]
pub struct ConstantMaskOp {
    #[attr(dense = "i64")]
    pub mask_dim_sizes: Attribute<'static>,
    pub result: Type<'static>,
}
