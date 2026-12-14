use super::*;

/// Base class for ROCDL tensor load/store to/from LDS.
#[mlir::op(
    "rocdl.tensor.store.from.lds",
    format = "$dgroup0 `,` $dgroup1 `,` $dgroup2 `,` $dgroup3 `,` $dgroup4 `,` $cachePolicy attr-dict `:` type($dgroup0) `,` type($dgroup1)",
    traits(FixedVectorOfLengthAndType<4, I32>(dgroup0), FixedVectorOfLengthAndType<8, I32>(dgroup1), FixedVectorOfLengthAndType<4, I32>(dgroup2), FixedVectorOfLengthAndType<4, I32>(dgroup3), FixedVectorOfLengthAndType<8, I32>(dgroup4), AnyAttrOf<(ROCDL_Gfx12NonAtomicCachePolicyCompatAttr,)>(cache_policy))
)]
pub struct TensorStoreFromLDSOp {
    pub dgroup0: ValueId,
    pub dgroup1: ValueId,
    #[dtype(is = "vector<4xi32>")]
    pub dgroup2: ValueId,
    #[dtype(is = "vector<4xi32>")]
    pub dgroup3: ValueId,
    #[dtype(is = "vector<8xi32>")]
    pub dgroup4: ValueId,
    #[name = "cachePolicy"]
    pub cache_policy: CachePolicy,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
}
