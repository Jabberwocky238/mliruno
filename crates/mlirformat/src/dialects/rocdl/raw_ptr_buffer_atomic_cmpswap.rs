use super::*;

#[mlir::op(
    "rocdl.raw.ptr.buffer.atomic.cmpswap",
    format = "$src `,` $cmp `,` $rsrc `,` $offset `,` $soffset `,` $aux attr-dict `:` type($res)",
    traits(AllTypesMatch(res, src, cmp), AtomicBufferAux(aux))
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
