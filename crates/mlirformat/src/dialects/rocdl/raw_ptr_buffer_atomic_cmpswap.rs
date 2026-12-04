#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("rocdl.raw.ptr.buffer.atomic.cmpswap", format = "$src `,` $cmp `,` $rsrc `,` $offset `,` $soffset `,` custom<CachePolicy>($aux) attr-dict `:` type($res)", results(res), effects(read(operand = 2), write(operand = 2)), ods("aux" = C::AnyOf(&[C::Dialect("rocdl.pre_gfx12_cache_policy"), C::Dialect("rocdl.gfx942_cache_policy"), C::Dialect("rocdl.gfx12_atomic_cache_policy"), C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }])), kinds(operands = [K::Any, K::Any, K::Any, K::Integer, K::Integer]))]
pub struct RawPtrBufferAtomicCmpSwap<'a> {
    #[slot(res)]
    pub src: ValueId,
    #[slot(res)]
    pub cmp: ValueId,
    #[slot(rsrc_ty)]
    pub rsrc: ValueId,
    #[slot(offset_ty)]
    pub offset: ValueId,
    #[slot(soffset_ty)]
    pub soffset: ValueId,
    pub aux: Option<Attribute<'a>>,
    pub alias_scopes: Option<Attribute<'a>>,
    pub noalias_scopes: Option<Attribute<'a>>,
    pub tbaa: Option<Attribute<'a>>,
    #[dtype(is = "!llvm.ptr<8>", strip = "llvm.ptr")]
    pub rsrc_ty: Type<'a>,
    #[dtype(is = i32)]
    pub offset_ty: Type<'a>,
    #[dtype(is = i32)]
    pub soffset_ty: Type<'a>,
    pub res: Type<'a>,
}
