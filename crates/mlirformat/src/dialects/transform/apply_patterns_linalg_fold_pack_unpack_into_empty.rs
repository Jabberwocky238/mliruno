#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// // TODO:
#[mlir::op("transform.apply_patterns.linalg.fold_pack_unpack_into_empty", format = "attr-dict")]
pub struct ApplyFoldPackUnpackIntoEmptyPatternsOp<'a> {
    #[attr(default = "false")]
    pub fold_single_use_only: Option<Attribute<'a>>,
}
