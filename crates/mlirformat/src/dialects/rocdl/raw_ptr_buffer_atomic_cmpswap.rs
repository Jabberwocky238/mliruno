use super::*;

#[mlir::op(
    "rocdl.raw.ptr.buffer.atomic.cmpswap",
    format = "$src `,` $cmp `,` $rsrc `,` $offset `,` $soffset `,` $aux attr-dict `:` type($res)",
    traits(AllTypesMatch(res, src, cmp), AnyAttrOf<(ROCDL_AtomicBufferCachePolicyCompatAttr,)>(aux), Reads(rsrc), Writes(rsrc), LLVM_Type(src, cmp, res), LLVM_PointerInAddressSpace<8>(rsrc), I32(offset, soffset))
)]
pub struct RawPtrBufferAtomicCmpSwapOp {
    pub src: ValueId,
    pub cmp: ValueId,
    pub rsrc: ValueId,
    #[dtype(is = i32)]
    pub offset: ValueId,
    #[dtype(is = i32)]
    pub soffset: ValueId,
    pub aux: CachePolicy,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
