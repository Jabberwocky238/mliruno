use super::*;

use crate::dialects::llvm::LlvmPtr;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.load.to.lds",
    format = "$globalPtr `,` $ldsPtr `,` $size `,` $offset `,` $aux attr-dict `:` type($globalPtr)",
    traits(LLVM_AnyPointer(global_ptr), LLVM_PointerInAddressSpace<3>(lds_ptr), AnyAttrOf<(ROCDL_PreGfx12CachePolicyCompatAttr,)>(aux), I32Attr(size), I32Attr(offset), Reads(global_ptr), Writes(lds_ptr))
)]
pub struct LoadToLDSOp {
    #[name = "globalPtr"]
    #[dtype(stripped = LlvmPtr)]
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
