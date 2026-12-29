use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.apply_patterns.vector.lower_transfer",
    format = "(`max_transfer_rank` `=` $max_transfer_rank^)? attr-dict",
    traits(I64Attr(max_transfer_rank))
)]
pub struct ApplyLowerTransferPatternsOp {
    #[attr(int = "i64", default = "1")]
    pub max_transfer_rank: Option<Attr>,
}
