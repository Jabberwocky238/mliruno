#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.OuterProduct`: Linear-algebraic outer product of vector1 and vector2.
///
/// Result Type must be a Matrix Type whose Column Type is a vector of
/// floating-point type.
///
/// Vector1 must have the same type as the Column Type in Result Type.
///
/// Vector2 must be a vector with the same Component Type as the Component
/// Type in Result Type. Its number of components must equal the number of
/// columns in Result Type.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.OuterProduct %vector1, %vector2 :
///     vector<3xf32>, vector<2xf32> -> !spirv.matrix<2 x vector<3xf32>>
/// ```
#[mlir::op("spirv.OuterProduct", format = "$vector1 `,` $vector2 attr-dict `:` type($vector1) `,` type($vector2) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Vector]))]
pub struct OuterProductOp<'a> {
    #[slot(vector1_ty)]
    pub vector1: ValueId,
    #[slot(vector2_ty)]
    pub vector2: ValueId,
    pub vector1_ty: Type<'a>,
    pub vector2_ty: Type<'a>,
    pub result: Type<'a>,
}
