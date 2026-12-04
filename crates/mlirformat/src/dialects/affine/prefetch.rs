#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `affine.prefetch`: affine prefetch operation
///
/// The `affine.prefetch` op prefetches data from a memref location described
/// with an affine subscript similar to affine.load, and has three attributes:
/// a read/write specifier, a locality hint, and a cache type specifier as shown
/// below:
///
/// ```mlir
/// affine.prefetch %0[%i, %j + 5], read, locality<3>, data : memref<400x400xi32>
/// ```
///
/// The read/write specifier is either 'read' or 'write', the locality hint
/// specifier ranges from locality<0> (no locality) to locality<3> (extremely
/// local keep in cache). The cache type specifier is either 'data' or 'instr'
/// and specifies whether the prefetch is performed on data cache or on
/// instruction cache.
///
/// Generic form only (custom C++ syntax).
#[mlir::op("affine.prefetch", traits(MemRefsNormalizable), ods("isWrite" = C::Bool, "isDataCache" = C::Bool))]
pub struct AffinePrefetchOp<'a> {
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[attr(name = "isWrite")]
    pub is_write: Attribute<'a>,
    #[attr(name = "localityHint", int = "i32")]
    pub locality_hint: Attribute<'a>,
    #[attr(name = "isDataCache")]
    pub is_data_cache: Attribute<'a>,
    pub map: Attribute<'a>,
    pub memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
}
