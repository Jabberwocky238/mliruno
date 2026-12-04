#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.raw.ptr.buffer.load.async.lds`: Async variant of raw.ptr.buffer.load.lds
///
/// Load from a buffer resource `rsrc` to `ldsPtr`, which must be uniform.
///
/// See `rocdl.load.async.to.lds` for overall semantics of such loads, noting that
/// here `voffset` can be lane-varying and that `rsrc` (which holds the base addres)
/// must, as always, be uniform.
///
/// Available on gfx9 and gfx10.
///
/// Example:
/// ```mlir
/// // Async buffer load to LDS via buffer resource pointer.
/// rocdl.raw.ptr.buffer.load.async.lds %rsrc, %ldsPtr, %size, %voffset, %soffset, %offset, 0
/// ```
#[mlir::op("rocdl.raw.ptr.buffer.load.async.lds", format = "$rsrc `,` $ldsPtr `,` $size `,` $voffset `,` $soffset `,` $offset `,` custom<CachePolicy>($aux) attr-dict", effects(read(operand = 0), write(operand = 1)), ods("aux" = C::AnyOf(&[C::Dialect("rocdl.pre_gfx12_cache_policy"), C::Dialect("rocdl.gfx942_cache_policy"), C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }])), kinds(operands = [K::Any, K::Any, K::Integer, K::Integer, K::Integer, K::Integer]))]
pub struct RawPtrBufferLoadAsyncLdsOp<'a> {
    #[slot(rsrc_ty)]
    pub rsrc: ValueId,
    #[slot(lds_ptr_ty, name = "ldsPtr")]
    pub lds_ptr: ValueId,
    #[slot(size_ty)]
    pub size: ValueId,
    #[slot(voffset_ty)]
    pub voffset: ValueId,
    #[slot(soffset_ty)]
    pub soffset: ValueId,
    #[slot(offset_ty)]
    pub offset: ValueId,
    pub aux: Option<Attribute<'a>>,
    pub alias_scopes: Option<Attribute<'a>>,
    pub noalias_scopes: Option<Attribute<'a>>,
    pub tbaa: Option<Attribute<'a>>,
    #[dtype(is = "!llvm.ptr<8>", strip = "llvm.ptr")]
    pub rsrc_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub lds_ptr_ty: Type<'a>,
    #[dtype(is = i32)]
    pub size_ty: Type<'a>,
    #[dtype(is = i32)]
    pub voffset_ty: Type<'a>,
    #[dtype(is = i32)]
    pub soffset_ty: Type<'a>,
    #[dtype(is = i32)]
    pub offset_ty: Type<'a>,
}
