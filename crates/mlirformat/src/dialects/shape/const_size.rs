#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.const_size`: Creates a constant of type `shape.size`
///
/// Creates a `shape.size` type representing the constant size given by `value`.
///
/// ```mlir
/// %x = shape.const_size 10
/// ```
#[mlir::op("shape.const_size", format = "$value attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects(), ods("value" = C::Index))]
pub struct ConstSizeOp<'a> {
    #[attr(int = "index")]
    pub value: Attribute<'a>,
    #[dtype(is = "!shape.size")]
    pub result: Type<'a>,
}
