#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xevm.prefetch`: Prefetch data into a cache subsystem.
///
/// Work-item issues a prefetch from global memory to cache:
/// * `ptr` - LLVM pointer with address space. Address space must be 1 (global)
///   or 4 (generic)
/// * `cache_control` - specify caching options
#[mlir::op("xevm.prefetch", format = "$ptr prop-dict attr-dict `:` `(` qualified(type($ptr)) `)`", ods("cache_control" = C::DialectCases("xevm.load_cache_control", Pick::OneOf(&["Use_Default", "L1uc_L2uc_L3uc", "L1uc_L2uc_L3c", "L1uc_L2c_L3uc", "L1uc_L2c_L3c", "L1c_L2uc_L3uc", "L1c_L2uc_L3c", "L1c_L2c_L3uc", "L1c_L2c_L3c", "L1s_L2uc_L3uc", "L1s_L2uc_L3c", "L1s_L2c_L3uc", "L1s_L2c_L3c", "ir"]))))]
pub struct PrefetchOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[attr(dialect = "xevm.load_cache_control")]
    pub cache_control: Option<Attribute<'a>>,
    pub ptr_ty: Type<'a>,
}
