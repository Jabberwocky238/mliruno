#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xevm.prefetch`: Prefetch data into a cache subsystem.
///
/// Work-item issues a prefetch from global memory to cache:
/// * `ptr` - LLVM pointer with address space. Address space must be 1 (global)
///   or 4 (generic)
/// * `cache_control` - specify caching options
#[mlir::op("xevm.prefetch", format = "$ptr prop-dict attr-dict `:` `(` qualified(type($ptr)) `)`")]
pub struct PrefetchOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[attr(dialect = "xevm.load_cache_control")]
    pub cache_control: Option<Attribute<'a>>,
    pub ptr_ty: Type<'a>,
}
