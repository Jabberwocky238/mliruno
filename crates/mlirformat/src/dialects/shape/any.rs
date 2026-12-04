#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.any`: Return any combination of the input shapes
///
/// This operation takes multiple input shapes or extent tensors and returns
/// some combination of their dimensions. This can be best seen with examples
/// below.
///
/// The result is undefined, but still side-effect free, in cases where the
/// inputs have differing ranks or differ in extents of shared dimensions.
///
/// Example:
/// ```mlir
/// %s0 = shape.any [2,?], [?,3] // [2,3]
/// %s1 = shape.any [?,?], [1,2] // [1,2]
/// ```
#[mlir::op("shape.any", format = "$inputs attr-dict `:` type($inputs) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects())]
pub struct AnyOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    pub inputs_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}
