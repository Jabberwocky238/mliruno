#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns that convert vector dialect ops to LLVM dialect ops. These
/// patterns require an "LLVMTypeConverter".
///
/// The patterns can be customized as follows:
/// - `reassociate_fp_reductions`: Allows LLVM to reassociate floating-point
///   reductions for speed.
/// - `force_32bit_vector_indices`: Allows the compiler to assume that vector
///   indices fit in 32-bit if that yields faster code.
#[mlir::op("transform.apply_conversion_patterns.vector.vector_to_llvm", format = "attr-dict")]
pub struct ApplyVectorToLLVMConversionPatternsOp<'a> {
    #[attr(default = "false")]
    pub reassociate_fp_reductions: Option<Attribute<'a>>,
    #[attr(default = "true")]
    pub force_32bit_vector_indices: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub use_vector_alignment: Option<Attribute<'a>>,
}
