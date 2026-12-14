use super::*;

#[mlir::op(
    "rocdl.raw.ptr.buffer.load.lds",
    format = "$rsrc `,` $ldsPtr `,` $size `,` $voffset `,` $soffset `,` $offset `,` $aux attr-dict",
    traits(LLVM_PointerInAddressSpace<8>(rsrc), LLVM_PointerInAddressSpace<3>(lds_ptr), I32(size), I32(voffset), I32(soffset), I32(offset), AnyAttrOf<(ROCDL_NonAtomicBufferCachePolicyCompatAttr,)>(aux), Reads(rsrc), Writes(lds_ptr))
)]
pub struct RawPtrBufferLoadLdsOp {
    pub rsrc: ValueId,
    #[name = "ldsPtr"]
    pub lds_ptr: ValueId,
    #[dtype(is = i32)]
    pub size: ValueId,
    #[dtype(is = i32)]
    pub voffset: ValueId,
    #[dtype(is = i32)]
    pub soffset: ValueId,
    #[dtype(is = i32)]
    pub offset: ValueId,
    pub aux: CachePolicy,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
}
