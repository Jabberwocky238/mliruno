use super::*;

#[mlir::op(
    "transform.apply_patterns.linalg.fold_pack_unpack_into_empty",
    format = "attr-dict"
)]
pub struct ApplyFoldPackUnpackIntoEmptyPatternsOp {
    #[attr(default = "false")]
    pub fold_single_use_only: Option<Attribute<'static>>,
}
