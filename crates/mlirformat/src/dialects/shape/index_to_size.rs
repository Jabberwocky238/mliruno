#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.index_to_size`: Converts a standard index to a shape size
///
/// Converts a standard index to a `shape.size`. This operation and its
/// inverse, `size_to_index`, facilitate index conversion between the standard
/// and the shape dialect.
///
/// The behavior is undefined for negative indices.
#[mlir::op("shape.index_to_size", format = "$arg attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Index]))]
pub struct IndexToSizeOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    #[dtype(is = index)]
    pub arg_ty: Type<'a>,
    #[dtype(is = "!shape.size")]
    pub result: Type<'a>,
}
