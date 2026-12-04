#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.size_to_index`: Casts between index types of the shape and standard dialect
///
/// Converts a `shape.size` to a standard index. This operation and its
/// inverse, `index_to_size`, facilitate index conversion between the standard
/// and the shape dialect. The behavior is undefined for unknown and invalid
/// arguments.
#[mlir::op("shape.size_to_index", format = "$arg attr-dict `:` type($arg)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(results = [K::Index]))]
pub struct SizeToIndexOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    pub arg_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}
