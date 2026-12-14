use super::*;

#[mlir::op(
    "rocdl.cluster.load.async.to.lds.b128",
    format = "$globalPtr `,` $ldsPtr `,` $offset `,` $cpol `,` $mask attr-dict `:` qualified(type($globalPtr)) `,` qualified(type($ldsPtr))",
    traits(LLVM_PointerInAddressSpace<1>(global_ptr), LLVM_PointerInAddressSpace<3>(lds_ptr), I32(mask), AnyAttrOf<(ROCDL_Gfx12NonAtomicCachePolicyCompatAttr,)>(cpol), I32Attr(offset), Reads(global_ptr), Writes(lds_ptr))
)]
pub struct ClusterLoadAsyncToLDSB128Op {
    #[name = "globalPtr"]
    pub global_ptr: ValueId,
    #[name = "ldsPtr"]
    pub lds_ptr: ValueId,
    #[attr(int = "i32")]
    pub offset: Attribute<'static>,
    pub cpol: CachePolicy,
    #[dtype(is = i32)]
    pub mask: ValueId,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
}
