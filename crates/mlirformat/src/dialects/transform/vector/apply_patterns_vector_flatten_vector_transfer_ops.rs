use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.apply_patterns.vector.flatten_vector_transfer_ops",
    format = "(`target_vector_bitwidth` `=` $target_vector_bitwidth^)? attr-dict",
    traits(UI32Attr(target_vector_bitwidth))
)]
pub struct ApplyFlattenVectorTransferOpsPatternsOp {
    #[attr(int = "ui32", default = "4294967295")]
    pub target_vector_bitwidth: Option<Attr>,
}
