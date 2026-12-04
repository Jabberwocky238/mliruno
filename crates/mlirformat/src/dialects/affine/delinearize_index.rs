#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from affine.gen.rs ----

/// `affine.delinearize_index`: delinearize an index
///
/// The `affine.delinearize_index` operation takes a single index value and
/// calculates the multi-index according to the given basis.
///
/// Example:
///
/// ```text
/// %indices:3 = affine.delinearize_index %linear_index into (%c16, %c224, %c224) : index, index, index
/// ```
///
/// In the above example, `%indices:3` conceptually holds the following:
///
/// ```text
/// #map0 = affine_map<()[s0] -> (s0 floordiv 50176)>
/// #map1 = affine_map<()[s0] -> ((s0 mod 50176) floordiv 224)>
/// #map2 = affine_map<()[s0] -> (s0 mod 224)>
/// %indices_0 = affine.apply #map0()[%linear_index]
/// %indices_1 = affine.apply #map1()[%linear_index]
/// %indices_2 = affine.apply #map2()[%linear_index]
/// ```
///
/// In other words, `%0:3 = affine.delinearize_index %x into (B, C)` produces
/// `%0 = {%x / (B * C), (%x mod (B * C)) / C, %x mod C}`.
///
/// The basis may either contain `N` or `N-1` elements, where `N` is the number of results.
/// If there are N basis elements, the first one will not be used during computations,
/// but may be used during analysis and canonicalization to eliminate terms from
/// the `affine.delinearize_index` or to enable conclusions about the total size of
/// `%linear_index`.
///
/// If the basis is fully provided, the delinearize_index operation is said to "have
/// an outer bound". The builders assume that an `affine.delinearize_index` has
/// an outer bound by default, as this is how the operation was initially defined.
///
/// That is, the example above could also have been written
/// ```mlir
/// %0:3 = affine.delinearize_index %linear_index into (244, 244) : index, index
/// ```
///
/// Note that, for symmetry with `getPaddedBasis()`, if `hasOuterBound` is `true`
/// when one of the `OpFoldResult` builders is called but the first element of the
/// basis is `nullptr`, that first element is ignored and the builder proceeds as if
/// there was no outer bound.
///
/// Due to the constraints of affine maps, all the basis elements must
/// be strictly positive. A dynamic basis element being 0 or negative causes
/// undefined behavior.
///
/// As with other affine operations, lowerings of delinearize_index may assume
/// that the underlying computations do not overflow the index type in a signed sense
/// - that is, the product of all basis elements is positive as an `index` as well.
#[mlir::op("affine.delinearize_index", format = "$linear_index `into` custom<DynamicIndexList>($dynamic_basis, $static_basis, \"{}\", \"::mlir::AsmParser::Delimiter::Paren\") attr-dict `:` type($multi_index)", results(multi_index), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise), effects(), ods("static_basis" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }))]
pub struct AffineDelinearizeIndexOp<'a> {
    #[slot(linear_index_ty)]
    pub linear_index: ValueId,
    #[slot(dynamic_basis_ty)]
    pub dynamic_basis: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_basis: Attribute<'a>,
    pub linear_index_ty: Type<'a>,
    #[dtype(is = index)]
    pub dynamic_basis_ty: Type<'a>,
    pub multi_index: Vec<Type<'a>>,
}
