#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collect patterns to lower a BF16 type vector.contract operation
/// to a FMA via emulation lowering using BF16 packed operations.
#[mlir::op("transform.apply_patterns.x86.vector_contract_bf16_to_fma", format = "attr-dict")]
pub struct ApplyVectorContractBF16ToFMAPatternsOp<'a> {
}
