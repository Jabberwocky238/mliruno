#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.CL.ldexp`: Builds y such that y = significand * 2^exponent.
///
/// Builds a floating-point number from x and the corresponding
/// integral exponent of two in exp:
///
/// significand * 2^exponent
///
/// The operand x must be a scalar or vector whose component type is
/// floating-point.
///
/// The exp operand must be a scalar or vector with integer component type.
/// The number of components in x and exp must be the same.
///
/// Result Type must be the same type as the type of x. Results are computed
/// per component.
///
/// #### Example:
///
/// ```mlir
/// %y = spirv.CL.ldexp %x, %exp : f32, i32 -> f32
/// %y = spirv.CL.ldexp %x, %exp : vector<3xf32>, vector<3xi32> -> vector<3xf32>
/// ```
#[mlir::op("spirv.CL.ldexp", format = "attr-dict $x `,` $exp `:` type($x) `,` type($exp) `->` type($y)", results(y), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct CLLdexpOp<'a> {
    #[slot(y)]
    pub x: ValueId,
    #[slot(exp_ty)]
    pub exp: ValueId,
    pub exp_ty: Type<'a>,
    pub y: Type<'a>,
}
