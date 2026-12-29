use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.global.load.lds",
    format = "$globalPtr `,` $ldsPtr `,` $size `,` $offset `,` $aux attr-dict",
    traits(LLVM_PointerInAddressSpace<1>(global_ptr), LLVM_PointerInAddressSpace<3>(lds_ptr), AnyAttrOf<(ROCDL_PreGfx12CachePolicyCompatAttr,)>(aux), I32Attr(size), I32Attr(offset), Reads(global_ptr), Writes(lds_ptr))
)]
pub struct GlobalLoadLDSOp {
    #[name = "globalPtr"]
    pub global_ptr: ValueId,
    #[name = "ldsPtr"]
    pub lds_ptr: ValueId,
    #[attr(int = "i32")]
    pub size: Attr,
    #[attr(int = "i32")]
    pub offset: Attr,
    pub aux: CachePolicy,
    pub alias_scopes: Option<Attr>,
    pub noalias_scopes: Option<Attr>,
    pub tbaa: Option<Attr>,
}
