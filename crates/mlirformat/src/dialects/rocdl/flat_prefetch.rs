use super::*;

#[mlir::op(
    "rocdl.flat.prefetch",
    format = "$ptr `,` $cachePolicy attr-dict `:` qualified(type($ptr))",
    traits(Gfx12CachePolicy(cache_policy))
)]
pub struct FlatPrefetchOp {
    pub ptr: ValueId,
    #[name = "cachePolicy"]
    pub cache_policy: CachePolicy,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
}
