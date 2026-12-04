#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.shape_of`: Returns shape of a value or shaped type operand
///
/// The operation takes a value or a shaped operand as an argument and it
/// returns a shape or extent tensor.
#[mlir::op("shape.shape_of", format = "$arg attr-dict `:` type($arg) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct ShapeOfOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    pub arg_ty: Type<'a>,
    pub result: Type<'a>,
}
