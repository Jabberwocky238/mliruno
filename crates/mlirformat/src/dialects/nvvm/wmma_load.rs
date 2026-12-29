use super::*;

use mlircontext::Attr;

/// Warp synchronous matrix load
#[mlir::op(
    "nvvm.wmma.load",
    format = "$ptr `,` $stride attr-dict `:` functional-type($ptr, $res)",
    traits(I32Attr(m, n, k), LLVM_AnyPointer(ptr), I32(stride), AnyTypeOf<(LLVM_AnyStruct, F64)>(res), WmmaLoad(ptr, m, n, k, eltype, frag, res))
)]
pub struct WMMALoadOp {
    pub ptr: ValueId,
    #[dtype(is = i32)]
    pub stride: ValueId,
    #[attr(int = "i32")]
    pub m: Attr,
    #[attr(int = "i32")]
    pub n: Attr,
    #[attr(int = "i32")]
    pub k: Attr,
    #[attr(dialect = "nvvm.mma_layout")]
    pub layout: Attr,
    #[attr(dialect = "nvvm.mma_type")]
    pub eltype: Attr,
    #[attr(dialect = "nvvm.mma_frag")]
    pub frag: Attr,
    pub res: Ty,
}
