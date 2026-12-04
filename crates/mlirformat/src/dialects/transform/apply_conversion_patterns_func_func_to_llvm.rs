#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns that convert Func dialect ops to LLVM dialect ops.
/// These patterns require an "LLVMTypeConverter".
#[mlir::op("transform.apply_conversion_patterns.func.func_to_llvm", format = "attr-dict")]
pub struct ApplyFuncToLLVMConversionPatternsOp<'a> {
}
