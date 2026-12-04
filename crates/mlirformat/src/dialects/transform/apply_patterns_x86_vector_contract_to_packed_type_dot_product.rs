#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collect patterns to lower a BF16/Int8 type vector.contract operation
/// to a BF16/Int8 dot-product.
#[mlir::op("transform.apply_patterns.x86.vector_contract_to_packed_type_dot_product", format = "attr-dict")]
pub struct ApplyVectorContractToPackedTypeDotProductPatternsOp<'a> {
}
