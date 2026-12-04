#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("nvvm.cp.async.shared.global", format = "$dst `,` $src `,` $size `,` `cache` `=` $modifier (`,` $cpSize^)? attr-dict `:` type($dst, $src, $cpSize)", ods("size" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "modifier" = C::DialectCases("nvvm.load_cache_modifier", Pick::OneOf(&["ca", "cg", "cs", "lu", "cv"]))))]
pub struct CpAsyncOp<'a> {
    #[slot(dst_ty)]
    pub dst: ValueId,
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(cp_size_ty, name = "cpSize")]
    pub cp_size: Vec<ValueId>,
    #[attr(int = "i32")]
    pub size: Attribute<'a>,
    #[attr(dialect = "nvvm<load_cache_modifier")]
    pub modifier: Attribute<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub dst_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<1>", strip = "llvm.ptr")]
    pub src_ty: Type<'a>,
    #[dtype(is = i32)]
    pub cp_size_ty: Type<'a>,
}
