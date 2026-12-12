use super::*;

#[mlir::op(
    "vector.create_mask",
    format = "$mask_dim_sizes attr-dict `:` qualified(type($result))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, CreateMask(mask_dim_sizes, result))
)]
pub struct CreateMaskOp {
    #[dtype(is = index)]
    pub mask_dim_sizes: Vec<ValueId>,
    pub result: Type<'static>,
}
