#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that vector contract operations should be lowered to
/// to ArmNeon dialect operations mapping to instructions from FEAT_BF16.
#[mlir::op("transform.apply_patterns.arm_neon.vector_contract_to_bfmmla", format = "attr-dict")]
pub struct ApplyArmNeonContractionToBFMMLAPatternsOp<'a> {
}
