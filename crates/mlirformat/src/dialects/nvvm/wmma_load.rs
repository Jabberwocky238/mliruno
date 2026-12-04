#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.wmma.load`: Warp synchronous matrix load
#[mlir::op("nvvm.wmma.load", format = "$ptr `,` $stride attr-dict `:` functional-type($ptr, $res)", results(res))]
pub struct WMMALoadOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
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
    #[attr(dialect = "nvvm.mma_frag")]
    pub frag: Attribute<'a>,
    #[dtype(strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
    #[dtype(is = i32)]
    pub stride_ty: Type<'a>,
    pub res: Type<'a>,
}
