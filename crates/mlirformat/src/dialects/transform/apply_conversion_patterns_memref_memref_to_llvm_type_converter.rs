#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// This operation provides an "LLVMTypeConverter" that lowers memref types to
/// LLVM types.
///
/// The type converter can be customized as follows:
/// - `use_aligned_alloc`: Use aligned_alloc in place of malloc for heap
///   allocations.
/// - `index_bitwidth`: Bitwidth of the index type, "0" indicates the size of a
///   machine word.
/// - `use_generic_functions`: Use generic allocation and deallocation functions
///   instead of the classic "malloc", "aligned_alloc" and "free" functions.
/// // TODO: the following two options don't really make sense for
/// // memref_to_llvm_type_converter specifically.
/// // We should have a single to_llvm_type_converter.
/// - `use_bare_ptr_call_conv`: Replace FuncOp's MemRef arguments with bare
///   pointers to the MemRef element types.
/// - `data-layout`: String description (LLVM format) of the data layout that is
///   expected on the produced module.
#[mlir::op("transform.apply_conversion_patterns.memref.memref_to_llvm_type_converter", format = "attr-dict")]
pub struct MemrefToLLVMTypeConverterOp<'a> {
    #[attr(default = "false", optional)]
    pub use_aligned_alloc: Option<Attribute<'a>>,
    #[attr(int = "i64", default = "64", optional)]
    pub index_bitwidth: Option<Attribute<'a>>,
    #[attr(default = "false", optional)]
    pub use_generic_functions: Option<Attribute<'a>>,
    #[attr(default = "false", optional)]
    pub use_bare_ptr_call_conv: Option<Attribute<'a>>,
    pub data_layout: Option<Attribute<'a>>,
}
