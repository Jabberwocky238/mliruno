#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Apply opt-in vector transfer permutation patterns that include:
///   - TransferReadPermutationLowering
///   - TransferWritePermutationLowering
///   - TransferOpReduceRank
///   - TransferWriteNonPermutationLowering
///
/// These patterns have the effect of rewriting a vector.transfer with an
/// arbitrary permutation_map to a vector.transfer with a permutation_map that
/// is a minor identity followed by a vector.transpose.
///
/// In other words, this makes the vector.transfer contiguous on the most minor
/// dimensions and materializes the permutation_map as a vector.transpose.
#[mlir::op("transform.apply_patterns.vector.transfer_permutation_patterns", format = "attr-dict")]
pub struct ApplyTransferPermutationPatternsOp<'a> {
}
