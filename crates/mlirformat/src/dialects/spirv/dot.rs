#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Dot`: Dot product of Vector 1 and Vector 2
///
/// Result Type must be a floating point scalar.
///
/// Vector 1 and Vector 2 must be vectors of the same type, and their component
/// type must be Result Type.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.Dot %v1, %v2 : vector<4xf32> -> f32
/// ```
#[mlir::op("spirv.Dot", format = "$vector1 `,` $vector2 attr-dict `:` type($vector1) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct DotOp<'a> {
    #[slot(vector1_ty)]
    pub vector1: ValueId,
    #[slot(vector1_ty)]
    pub vector2: ValueId,
    pub vector1_ty: Type<'a>,
    pub result: Type<'a>,
}
