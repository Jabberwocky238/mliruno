#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.tensor.store.from.lds`: Base class for ROCDL tensor load/store to/from LDS.
///
/// Moves tiles of tensor data between global memory and LDS. The tile is
/// described by the $dgroup descriptors. 5 $dgroup descriptors allows for
/// movement of up to 5D tensors. $cachePolicy describes the memory scope and an
/// indicator of expected data re-use.
///
/// This op is for gfx1250+ architectures.
///
/// Example:
/// ```mlir
/// // Tensor load from global memory to LDS using 4 descriptor groups.
/// rocdl.tensor.load.to.lds %dg0, %dg1, %dg2, %dg3, %dg4, 0 : vector<4xi32>, vector<8xi32>
///
/// // Tensor store from LDS to global memory using 4 descriptor groups.
/// rocdl.tensor.store.from.lds %dg0, %dg1, %dg2, %dg3, %dg4, 0 : vector<4xi32>, vector<8xi32>
/// ```
#[mlir::op("rocdl.tensor.store.from.lds", format = "$dgroup0 `,` $dgroup1 `,` $dgroup2 `,` $dgroup3 `,` $dgroup4 `,` custom<CachePolicy>($cachePolicy) attr-dict `:` type($dgroup0) `,` type($dgroup1)", ods("cachePolicy" = C::AnyOf(&[C::Dialect("rocdl.gfx12_cache_policy"), C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }])), kinds(operands = [K::Vector, K::Vector, K::Vector, K::Vector, K::Vector]))]
pub struct TensorStoreFromLDSOp<'a> {
    #[slot(dgroup0_ty)]
    pub dgroup0: ValueId,
    #[slot(dgroup1_ty)]
    pub dgroup1: ValueId,
    #[slot(dgroup2_ty)]
    pub dgroup2: ValueId,
    #[slot(dgroup3_ty)]
    pub dgroup3: ValueId,
    #[slot(dgroup4_ty)]
    pub dgroup4: ValueId,
    #[attr(name = "cachePolicy")]
    pub cache_policy: Option<Attribute<'a>>,
    pub alias_scopes: Option<Attribute<'a>>,
    pub noalias_scopes: Option<Attribute<'a>>,
    pub tbaa: Option<Attribute<'a>>,
    #[dtype(is = "vector<4xi32>")]
    pub dgroup0_ty: Type<'a>,
    #[dtype(is = "vector<8xi32>")]
    pub dgroup1_ty: Type<'a>,
    #[dtype(is = "vector<4xi32>")]
    pub dgroup2_ty: Type<'a>,
    #[dtype(is = "vector<4xi32>")]
    pub dgroup3_ty: Type<'a>,
    #[dtype(is = "vector<8xi32>")]
    pub dgroup4_ty: Type<'a>,
}
