//! func 方言的变换 op（`transform.func.*` 与 `transform.apply_patterns.func.*` 等）

#[allow(unused_imports)]
use super::*;

mod apply_conversion_patterns_func_func_to_llvm;
mod cast_and_call;
mod deduplicate_func_args;
mod replace_func_signature;

pub use apply_conversion_patterns_func_func_to_llvm::ApplyFuncToLLVMConversionPatternsOp;
pub use cast_and_call::CastAndCallOp;
pub use deduplicate_func_args::DeduplicateFuncArgsOp;
pub use replace_func_signature::ReplaceFuncSignatureOp;
