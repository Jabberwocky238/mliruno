use super::*;

#[mlir::op(
    "vector.create_mask",
    format = "$mask_dim_sizes attr-dict `:` qualified(type($result))",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct CreateMaskOp {
    #[slot(mask_dim_sizes_ty)]
    pub mask_dim_sizes: Vec<ValueId>,
    #[dtype(is = index)]
    pub mask_dim_sizes_ty: Type<'static>,
    pub result: Type<'static>,
}
