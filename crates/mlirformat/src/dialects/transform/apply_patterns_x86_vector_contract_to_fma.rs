#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collect patterns to lower a F32 type vector.contract operation to a FMA.
#[mlir::op("transform.apply_patterns.x86.vector_contract_to_fma", format = "attr-dict")]
pub struct ApplyVectorContractToFMAPatternsOp<'a> {
}
