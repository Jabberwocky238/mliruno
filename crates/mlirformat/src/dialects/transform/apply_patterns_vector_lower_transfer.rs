#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that vector transfer operations should be lowered to finer-grained
/// vector primitives.
///
/// This is usually a late step that is run after bufferization as part of the
/// process of lowering to e.g. LLVM or NVVM.
#[mlir::op("transform.apply_patterns.vector.lower_transfer", format = "(`max_transfer_rank` `=` $max_transfer_rank^)? attr-dict")]
pub struct ApplyLowerTransferPatternsOp<'a> {
    #[attr(int = "i64", default = "1")]
    pub max_transfer_rank: Option<Attribute<'a>>,
}
