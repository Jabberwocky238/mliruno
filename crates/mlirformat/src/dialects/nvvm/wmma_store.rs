#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.wmma.store`: Warp synchronous matrix store
#[mlir::op("nvvm.wmma.store", format = "$ptr `,` $stride `,` $args attr-dict `:` qualified(type($ptr)) `,` type($args)")]
pub struct WMMAStoreOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    #[slot(stride_ty)]
    pub stride: ValueId,
    #[attr(int = "i32")]
    pub m: Attribute<'a>,
    #[attr(int = "i32")]
    pub n: Attribute<'a>,
    #[attr(int = "i32")]
    pub k: Attribute<'a>,
    #[attr(dialect = "nvvm.mma_layout")]
    pub layout: Attribute<'a>,
    #[attr(dialect = "nvvm.mma_type")]
    pub eltype: Attribute<'a>,
    #[dtype(strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
    pub args_ty: Vec<Type<'a>>,
    #[dtype(is = i32)]
    pub stride_ty: Type<'a>,
}
