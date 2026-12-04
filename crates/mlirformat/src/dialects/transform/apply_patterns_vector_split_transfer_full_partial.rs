#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that vector transfer operations should be split to full and
/// partial parts.
///
/// This is usually a late step that is run after bufferization as part of the
/// process of lowering to e.g. LLVM or NVVM.
#[mlir::op("transform.apply_patterns.vector.split_transfer_full_partial", format = "(`split_transfer_strategy` `=` $split_transfer_strategy^)? attr-dict")]
pub struct ApplySplitTransferFullPartialPatternsOp<'a> {
    #[attr(int = "i32", default = "2")]
    pub split_transfer_strategy: Option<VectorTransferSplit>,
}
