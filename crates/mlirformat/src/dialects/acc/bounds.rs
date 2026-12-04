#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.bounds`: Represents normalized bounds information for acc data clause.
///
/// This operation is used to record bounds used in acc data clause in a
/// normalized fashion (zero-based). This works well with the `PointerLikeType`
/// requirement in data clauses - since a `lowerbound` of 0 means looking
/// at data at the zero offset from pointer.
///
/// The operation must have an `upperbound` or `extent` (or both are allowed -
/// but not checked for consistency). When the source language's arrays are
/// not zero-based, the `startIdx` must specify the zero-position index.
///
/// The `stride` represents the distance between consecutive elements. For
/// multi-dimensional arrays, the `stride` for each outer dimension must account
/// for the complete size of all inner dimensions.
///
/// The `strideInBytes` flag indicates that the `stride` is specified in bytes
/// rather than the number of elements.
///
/// Examples below show copying a slice of 10-element array except first element.
/// Note that the examples use extent in data clause for C++ and upperbound
/// for Fortran (as per 2.7.1). To simplify examples, the constants are used
/// directly in the acc.bounds operands - this is not the syntax of operation.
///
/// C++:
/// ```text
/// int array[10];
/// #pragma acc copy(array[1:9])
/// ```
/// =>
/// ```mlir
/// acc.bounds lb(1) ub(9) extent(9) startIdx(0) stride(1)
/// ```
///
/// Fortran:
/// ```text
/// integer :: array(1:10)
/// !$acc copy(array(2:10))
/// ```
/// =>
/// ```mlir
/// acc.bounds lb(1) ub(9) extent(9) startIdx(1) stride(1)
/// ```
#[mlir::op("acc.bounds", format = "oilist( `lowerbound` `(` $lowerbound `:` type($lowerbound) `)` | `upperbound` `(` $upperbound `:` type($upperbound) `)` | `extent` `(` $extent `:` type($extent) `)` | `stride` `(` $stride `:` type($stride) `)` | `startIdx` `(` $startIdx `:` type($startIdx) `)` ) attr-dict", results(result), traits(AttrSizedOperandSegments), effects(), ods("strideInBytes" = C::Bool))]
pub struct DataBoundsOp<'a> {
    #[slot(lowerbound_ty)]
    pub lowerbound: Vec<ValueId>,
    #[slot(upperbound_ty)]
    pub upperbound: Vec<ValueId>,
    #[slot(extent_ty)]
    pub extent: Vec<ValueId>,
    #[slot(stride_ty)]
    pub stride: Vec<ValueId>,
    #[slot(start_idx_ty, name = "startIdx")]
    pub start_idx: Vec<ValueId>,
    #[attr(name = "strideInBytes", default = "false")]
    pub stride_in_bytes: Option<Attribute<'a>>,
    pub lowerbound_ty: Vec<Type<'a>>,
    pub upperbound_ty: Vec<Type<'a>>,
    pub extent_ty: Vec<Type<'a>>,
    pub stride_ty: Vec<Type<'a>>,
    pub start_idx_ty: Vec<Type<'a>>,
    #[dtype(is = "!acc.data_bounds_ty")]
    pub result: Type<'a>,
}
