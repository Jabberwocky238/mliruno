use super::*;

use mlircontext::Attr;

#[mlir::op(
    "vector.constant_mask",
    format = "$mask_dim_sizes attr-dict `:` qualified(type($result))",
    traits(Pure, ConstantMask(mask_dim_sizes, result))
)]
pub struct ConstantMaskOp {
    #[attr(dense = "i64")]
    pub mask_dim_sizes: Attr,
    pub result: Ty,
}
