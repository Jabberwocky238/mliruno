#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Ldexp`: Builds y such that y = significand * 2^exponent
///
/// Builds a floating-point number from x and the corresponding
/// integral exponent of two in exp:
///
/// significand * 2^exponent
///
/// If this product is too large to be finitely represented in the floating-point
/// type, the resulting value is poison. If exp is greater than +128 (single
/// precision), +1024 (double precision) or +16 (half precision), the resulting
/// value is poison. If exp is less than -126 (single precision) or -1022 (double
/// precision), the result may be flushed to zero. Additionally, splitting the
/// value into a significand and exponent using frexp and then reconstructing a
/// floating-point value using ldexp should yield the original input for zero and
/// all finite non-denormalized values.
///
/// The operand x must be a scalar or vector whose component type is floating-point.
///
/// The exp operand must be a scalar or vector with integer component type.
/// The number of components in x and exp must be the same.
///
/// Result Type must be the same type as the type of x. Results are computed per
/// component.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %y = spirv.GL.Ldexp %x : f32, %exp : i32 -> f32
/// %y = spirv.GL.Ldexp %x : vector<3xf32>, %exp : vector<3xi32> -> vector<3xf32>
/// ```
#[mlir::op("spirv.GL.Ldexp", format = "attr-dict $x `:` type($x) `,` $exp `:` type($exp) `->` type($y)", results(y), effects())]
pub struct GLLdexpOp<'a> {
    #[slot(y)]
    pub x: ValueId,
    #[slot(exp_ty)]
    pub exp: ValueId,
    pub exp_ty: Type<'a>,
    pub y: Type<'a>,
}
