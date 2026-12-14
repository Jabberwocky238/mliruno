use super::*;

#[mlir::op(
    "rocdl.raw.buffer.atomic.cmpswap",
    format = "attr-dict `(` $src `,` $cmp `,` $rsrc `,` $offset `,` $soffset `,` $aux `)` `:` type($res) `,` type($rsrc)",
    traits(AllTypesMatch(res, src, cmp), AnyAttrOf<(ROCDL_AtomicBufferCachePolicyCompatAttr,)>(aux))
)]
pub struct RawBufferAtomicCmpSwapOp {
    pub src: ValueId,
    pub cmp: ValueId,
    pub rsrc: ValueId,
    #[dtype(is = i32)]
    pub offset: ValueId,
    #[dtype(is = i32)]
    pub soffset: ValueId,
    pub aux: CachePolicy,
    pub res: Type<'static>,
}
