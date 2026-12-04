#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns that convert ops from the specified dialect to LLVM
/// dialect ops. These patterns require an "LLVMTypeConverter".
///
/// Note: Only dialects that implement the `ConvertToLLVMPatternInterface` are
/// supported. Any conversion target modifications by interface implementations
/// are currently ignored. The conversion target is fully specified by the
/// enclosing "apply_conversion_patterns" op.
#[mlir::op("transform.apply_conversion_patterns.dialect_to_llvm", format = "$dialect_name attr-dict", ods("dialect_name" = C::Str))]
pub struct ApplyToLLVMConversionPatternsOp<'a> {
    pub dialect_name: Attribute<'a>,
}
