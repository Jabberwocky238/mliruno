#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Apply opt-in patterns that lower vector.mask operations surrounding
/// side-effecting ops:
///   - MaskedTransferReadOpPattern
///   - MaskedTransferWriteOpPattern
///   - MaskedGatherOpPattern
///
/// This is usually a late step that is run after bufferization as part of the
/// process of lowering to e.g. LLVM or NVVM.
#[mlir::op("transform.apply_patterns.vector.lower_masked_transfers", format = "attr-dict")]
pub struct ApplyLowerMaskedTransfersPatternsOp<'a> {
}
