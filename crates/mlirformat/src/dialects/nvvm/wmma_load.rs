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
    pub layout: MMALayout,
    pub eltype: MMATypes,
    pub frag: MMAFrag,
    pub res: Ty,
}
