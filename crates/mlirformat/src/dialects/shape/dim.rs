#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.dim`: Gets the specified extent from the shape of a shaped input
///
/// Gets the extent indexed by `dim` from the shape of the `value` operand. If
/// the index is error or out-of-bound then it returns an invalid size if the
/// return type carries error information else the behavior is undefined.
///
/// This is a convenience op that performs the equivalent of getting the extent
/// of a shape (e.g., `dim(x, i) == get_extent(shape_of(x), i)`).
#[mlir::op("shape.dim", format = "$value `,` $index attr-dict `:` type($value) `,`type($index) `->` type($extent)", results(extent), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct DimOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    pub value_ty: Type<'a>,
    pub index_ty: Type<'a>,
    pub extent: Type<'a>,
}
