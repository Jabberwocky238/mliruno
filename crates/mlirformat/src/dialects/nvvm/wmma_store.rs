use super::*;

/// Warp synchronous matrix store
#[mlir::op(
    "nvvm.wmma.store",
    format = "$ptr `,` $stride `,` $args attr-dict `:` qualified(type($ptr)) `,` type($args)",
    traits(I32Attr(m, n, k), LLVM_AnyPointer(ptr), LLVM_Type(args), I32(stride), WmmaStore(ptr, m, n, k, eltype, args))
)]
pub struct WMMAStoreOp {
    pub ptr: ValueId,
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
    pub args: Vec<ValueId>,
    #[dtype(is = i32)]
    pub stride: ValueId,
}
