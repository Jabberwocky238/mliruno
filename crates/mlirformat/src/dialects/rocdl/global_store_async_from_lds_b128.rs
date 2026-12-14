use super::*;

#[mlir::op(
    "rocdl.global.store.async.from.lds.b128",
    format = "$globalPtr `,` $ldsPtr `,` $offset `,` $aux attr-dict `:` qualified(type($globalPtr)) `,` qualified(type($ldsPtr))",
    traits(LLVM_PointerInAddressSpace<1>(global_ptr), LLVM_PointerInAddressSpace<3>(lds_ptr), AnyAttrOf<(ROCDL_Gfx12NonAtomicCachePolicyCompatAttr,)>(aux), I32Attr(offset), Writes(global_ptr), Reads(lds_ptr))
)]
pub struct GlobalStoreAsyncFromLDSB128Op {
    #[name = "globalPtr"]
    pub global_ptr: ValueId,
    #[name = "ldsPtr"]
    pub lds_ptr: ValueId,
    #[attr(int = "i32")]
    pub offset: Attribute<'static>,
    pub aux: CachePolicy,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
}
