use super::*;

#[mlir::op(
    "rocdl.raw.ptr.buffer.load",
    format = "$rsrc `,` $offset `,` $soffset `,` $aux attr-dict `:` type($res)",
    traits(LLVM_PointerInAddressSpace<8>(rsrc), I32(offset), I32(soffset), LLVM_Type(res), AnyAttrOf<(ROCDL_NonAtomicBufferCachePolicyCompatAttr,)>(aux), Reads(rsrc))
)]
pub struct RawPtrBufferLoadOp {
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
