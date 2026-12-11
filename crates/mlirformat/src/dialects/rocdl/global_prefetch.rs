use super::*;

#[mlir::op(
    "rocdl.global.prefetch",
    format = "$ptr `,` $cachePolicy attr-dict `:` qualified(type($ptr))"
)]
pub struct GlobalPrefetchOp {
    pub ptr: ValueId,
    #[name = "cachePolicy"]
    pub cache_policy: CachePolicy,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
}
