use super::*;

#[mlir::op(
    "rocdl.raw.ptr.buffer.atomic.fadd",
    format = "$vdata `,` $rsrc `,` $offset `,` $soffset `,` $aux attr-dict `:` type($vdata)",
    traits(AllTypesMatch(res, vdata), AtomicBufferAux(aux))
)]
pub struct RawPtrBufferAtomicFaddOp {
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
    pub res: Type<'static>,
}
