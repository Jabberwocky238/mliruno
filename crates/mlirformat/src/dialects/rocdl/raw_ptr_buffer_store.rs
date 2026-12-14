use super::*;

#[mlir::op(
    "rocdl.raw.ptr.buffer.store",
    format = "$vdata `,` $rsrc `,` $offset `,` $soffset `,` $aux attr-dict `:` type($vdata)",
    traits(LLVM_Type(vdata), LLVM_PointerInAddressSpace<8>(rsrc), I32(offset), I32(soffset), AnyAttrOf<(ROCDL_NonAtomicBufferCachePolicyCompatAttr,)>(aux), Writes(rsrc))
)]
pub struct RawPtrBufferStoreOp {
    pub vdata: ValueId,
    pub rsrc: ValueId,
    #[dtype(is = i32)]
    pub offset: ValueId,
    #[dtype(is = i32)]
    pub soffset: ValueId,
    pub aux: CachePolicy,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
}
