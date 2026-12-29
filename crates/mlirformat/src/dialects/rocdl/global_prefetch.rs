use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.global.prefetch",
    format = "$ptr `,` $cachePolicy attr-dict `:` qualified(type($ptr))",
    traits(AnyAttrOf<(ROCDL_Gfx12NonAtomicCachePolicyCompatAttr,)>(cache_policy), Writes(ptr), Reads(ptr), LLVM_PointerInAddressSpace<1>(ptr))
)]
pub struct GlobalPrefetchOp {
    pub ptr: ValueId,
    #[name = "cachePolicy"]
    pub cache_policy: CachePolicy,
    pub alias_scopes: Option<Attr>,
    pub noalias_scopes: Option<Attr>,
    pub tbaa: Option<Attr>,
}
