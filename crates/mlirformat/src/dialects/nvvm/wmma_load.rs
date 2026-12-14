use super::*;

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
    pub m: Attribute<'static>,
    #[attr(int = "i32")]
    pub n: Attribute<'static>,
    #[attr(int = "i32")]
    pub k: Attribute<'static>,
    #[attr(dialect = "nvvm.mma_layout")]
    pub layout: Attribute<'static>,
    #[attr(dialect = "nvvm.mma_type")]
    pub eltype: Attribute<'static>,
    #[attr(dialect = "nvvm.mma_frag")]
    pub frag: Attribute<'static>,
    pub res: Type<'static>,
}
