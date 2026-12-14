use super::*;

#[mlir::op(
    "transform.apply_conversion_patterns.memref.memref_to_llvm_type_converter",
    format = "attr-dict",
    traits(BoolAttr(use_aligned_alloc), I64Attr(index_bitwidth), BoolAttr(use_generic_functions), BoolAttr(use_bare_ptr_call_conv), StrAttr(data_layout))
)]
pub struct MemrefToLLVMTypeConverterOp {
    pub use_aligned_alloc: Option<Attribute<'static>>,
    #[attr(int = "i64")]
    pub index_bitwidth: Option<Attribute<'static>>,
    pub use_generic_functions: Option<Attribute<'static>>,
    pub use_bare_ptr_call_conv: Option<Attribute<'static>>,
    pub data_layout: Option<Attribute<'static>>,
}
