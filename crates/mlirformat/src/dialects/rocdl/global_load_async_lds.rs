use super::*;

/// Version of rocdl.load.async.to.lds specialized to global pointers
#[mlir::op(
    "rocdl.global.load.async.lds",
    format = "$globalPtr `,` $ldsPtr `,` $size `,` $offset `,` $aux attr-dict `:` qualified(type($globalPtr)) `,` qualified(type($ldsPtr))",
    traits(LLVM_PointerInAddressSpace<1>(global_ptr), LLVM_PointerInAddressSpace<3>(lds_ptr), AnyAttrOf<(ROCDL_PreGfx12CachePolicyCompatAttr,)>(aux), I32Attr(size), I32Attr(offset), Reads(global_ptr), Writes(lds_ptr))
)]
pub struct GlobalLoadAsyncLDSOp {
    #[name = "globalPtr"]
    pub global_ptr: ValueId,
    #[name = "ldsPtr"]
    pub lds_ptr: ValueId,
    #[attr(int = "i32")]
    pub size: Attribute<'static>,
    #[attr(int = "i32")]
    pub offset: Attribute<'static>,
    pub aux: CachePolicy,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
}
