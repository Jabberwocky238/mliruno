#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Asynchronously loads 128 bits of data from a global memory pointer
/// to a Local Data Share (LDS) pointer.
///
/// Available on gfx1250+.
///
/// Example:
/// ```mlir
/// // Async 128-bit load from global to LDS.
/// rocdl.global.load.async.to.lds.b128 %src, %dst, 0, 0 : !llvm.ptr<1>, !llvm.ptr<3>
/// ```
#[mlir::op("rocdl.global.load.async.to.lds.b128", format = "$globalPtr `,` $ldsPtr `,` $offset `,` custom<CachePolicy>($aux) attr-dict `:` qualified(type($globalPtr)) `,` qualified(type($ldsPtr))", effects(read(operand = 0), write(operand = 1)), ods("offset" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "aux" = C::AnyOf(&[C::Dialect("rocdl.gfx12_cache_policy"), C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }])))]
pub struct GlobalLoadAsyncToLDSB128Op<'a> {
    #[slot(global_ptr_ty, name = "globalPtr")]
    pub global_ptr: ValueId,
    #[slot(lds_ptr_ty, name = "ldsPtr")]
    pub lds_ptr: ValueId,
    #[attr(int = "i32")]
    pub offset: Attribute<'a>,
    pub aux: Option<Attribute<'a>>,
    pub alias_scopes: Option<Attribute<'a>>,
    pub noalias_scopes: Option<Attribute<'a>>,
    pub tbaa: Option<Attribute<'a>>,
    #[dtype(is = "!llvm.ptr<1>", strip = "llvm.ptr")]
    pub global_ptr_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub lds_ptr_ty: Type<'a>,
}
