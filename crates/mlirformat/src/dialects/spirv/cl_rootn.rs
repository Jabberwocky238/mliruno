#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.CL.rootn`: Compute the n-th root of x, where n is an integer.
///
/// Result is the n-th root of x, where n is an integer.
///
/// The operand x must be a scalar or vector whose component type is
/// floating-point.
///
/// The n operand must be a scalar or vector with integer component type.
/// The number of components in x and n must be the same.
///
/// Result Type must be the same type as the type of x. Results are computed
/// per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.CL.rootn %0, %1 : f32, i32 -> f32
/// %2 = spirv.CL.rootn %0, %1 : vector<3xf32>, vector<3xi32> -> vector<3xf32>
/// ```
#[mlir::op("spirv.CL.rootn", format = "attr-dict $x `,` $n `:` type($x) `,` type($n) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct CLRootnOp<'a> {
    #[slot(result)]
    pub x: ValueId,
    #[slot(n_ty)]
    pub n: ValueId,
    pub n_ty: Type<'a>,
    pub result: Type<'a>,
}
