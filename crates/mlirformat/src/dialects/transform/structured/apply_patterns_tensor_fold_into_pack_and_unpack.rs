use super::*;

#[mlir::op(
    "transform.apply_patterns.tensor.fold_into_pack_and_unpack",
    format = "attr-dict"
)]
pub struct ApplyFoldIntoPackAndUnpackPatternsOp {

}
