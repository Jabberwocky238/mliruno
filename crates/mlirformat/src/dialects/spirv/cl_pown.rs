#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.CL.pown`: Compute x to the power y, where y is an integer.
///
/// Result is x raised to the power y, where y is an integer.
///
/// The operand x must be a scalar or vector whose component type is
/// floating-point.
///
/// The y operand must be a scalar or vector with integer component type.
/// The number of components in x and y must be the same.
///
/// Result Type must be the same type as the type of x. Results are computed
/// per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.CL.pown %0, %1 : f32, i32 -> f32
/// %2 = spirv.CL.pown %0, %1 : vector<3xf32>, vector<3xi32> -> vector<3xf32>
/// ```
#[mlir::op("spirv.CL.pown", format = "attr-dict $x `,` $y `:` type($x) `,` type($y) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct CLPownOp<'a> {
    #[slot(result)]
    pub x: ValueId,
    #[slot(y_ty)]
    pub y: ValueId,
    pub y_ty: Type<'a>,
    pub result: Type<'a>,
}
