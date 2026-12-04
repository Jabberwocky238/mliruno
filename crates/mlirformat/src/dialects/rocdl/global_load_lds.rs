#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("rocdl.global.load.lds", format = "$globalPtr `,` $ldsPtr `,` $size `,` $offset `,` custom<CachePolicy>($aux) attr-dict", effects(read(operand = 0), write(operand = 1)), ods("size" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "offset" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "aux" = C::AnyOf(&[C::Dialect("rocdl.pre_gfx12_cache_policy"), C::Dialect("rocdl.gfx942_cache_policy"), C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }])))]
pub struct GlobalLoadLDSOp<'a> {
    #[slot(global_ptr_ty, name = "globalPtr")]
    pub global_ptr: ValueId,
    #[slot(lds_ptr_ty, name = "ldsPtr")]
    pub lds_ptr: ValueId,
    #[attr(int = "i32")]
    pub size: Attribute<'a>,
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
