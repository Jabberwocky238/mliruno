use super::*;

use mlircontext::Attr;

/// Warp synchronous matrix store
#[mlir::op(
    "nvvm.wmma.store",
    format = "$ptr `,` $stride `,` $args attr-dict `:` qualified(type($ptr)) `,` type($args)",
    traits(I32Attr(m, n, k), LLVM_AnyPointer(ptr), LLVM_Type(args), I32(stride), WmmaStore(ptr, m, n, k, eltype, args))
)]
pub struct WMMAStoreOp {
    pub ptr: ValueId,
    #[attr(int = "i32")]
    pub m: Attr,
    #[attr(int = "i32")]
    pub n: Attr,
    #[attr(int = "i32")]
    pub k: Attr,
    pub layout: MMALayout,
    pub eltype: MMATypes,
    pub args: Vec<ValueId>,
    #[dtype(is = i32)]
    pub stride: ValueId,
}
