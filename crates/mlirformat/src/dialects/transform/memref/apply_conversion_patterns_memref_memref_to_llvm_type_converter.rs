use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.apply_conversion_patterns.memref.memref_to_llvm_type_converter",
    format = "attr-dict",
    traits(BoolAttr(use_aligned_alloc), I64Attr(index_bitwidth), BoolAttr(use_generic_functions), BoolAttr(use_bare_ptr_call_conv), StrAttr(data_layout))
)]
pub struct MemrefToLLVMTypeConverterOp {
    pub use_aligned_alloc: Option<Attr>,
    #[attr(int = "i64")]
    pub index_bitwidth: Option<Attr>,
    pub use_generic_functions: Option<Attr>,
    pub use_bare_ptr_call_conv: Option<Attr>,
    pub data_layout: Option<Attr>,
}
