#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.shape_eq`: Returns whether the input shapes or extent tensors are equal
///
/// Takes one or more shape or extent tensor operands and determines whether
/// they are equal. When extent tensors are compared to shapes they are
/// regarded as their equivalent non-error shapes. Error shapes can be tested
/// for equality like any other shape value, meaning that the error value is
/// equal to itself.
#[mlir::op("shape.shape_eq", format = "$shapes attr-dict `:` type($shapes)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects(), kinds(results = [K::Integer]))]
pub struct ShapeEqOp<'a> {
    #[slot(shapes_ty)]
    pub shapes: Vec<ValueId>,
    pub shapes_ty: Vec<Type<'a>>,
    #[dtype(is = i1)]
    pub result: Type<'a>,
}
