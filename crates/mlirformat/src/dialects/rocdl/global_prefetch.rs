#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Prefetches 1 byte of data per lane from global memory into the WGP-cache or L2-cache.
/// Available on gfx1250+.
///
/// Example:
/// ```mlir
/// // Prefetch from global memory into cache.
/// rocdl.global.prefetch %ptr, 0 : !llvm.ptr<1>
/// ```
#[mlir::op("rocdl.global.prefetch", format = "$ptr `,` custom<CachePolicy>($cachePolicy) attr-dict `:` qualified(type($ptr))", effects(write(operand = 0), read(operand = 0)), ods("cachePolicy" = C::AnyOf(&[C::Dialect("rocdl.gfx12_cache_policy"), C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }])))]
pub struct GlobalPrefetchOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[attr(name = "cachePolicy")]
    pub cache_policy: Option<Attribute<'a>>,
    pub alias_scopes: Option<Attribute<'a>>,
    pub noalias_scopes: Option<Attribute<'a>>,
    pub tbaa: Option<Attribute<'a>>,
    #[dtype(is = "!llvm.ptr<1>", strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
}
