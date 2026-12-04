#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ImageFetch`: Fetch a single texel from an image whose Sampled operand is 1.
///
/// Result Type must be a vector of four components of floating-point type or
/// integer type. Its components must be the same as Sampled Type of the underlying
/// OpTypeImage (unless that underlying Sampled Type is OpTypeVoid).
///
/// Image must be an object whose type is OpTypeImage. Its Dim operand must not be
/// Cube, and its Sampled operand must be 1.
///
/// Coordinate must be a scalar or vector of integer type. It contains (u[, v] … [,
/// array layer]) as needed by the definition of Sampled Image.
///
/// Image Operands encodes what operands follow, as per Image Operands.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.ImageFetch %1, %2 : !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, R32f>, vector<2xsi32> -> vector<4xf32>
/// ```
#[mlir::op("spirv.ImageFetch", format = "$image `,` $coordinate custom<ImageOperands>($image_operands) ( `,` $operand_arguments^)? attr-dict `:` type($image) `,` type($coordinate) ( `,` type($operand_arguments)^)? `->` type($result)", results(result), ods("image_operands" = C::Dialect("spirv.image_operands")))]
pub struct ImageFetchOp<'a> {
    #[slot(image_ty)]
    pub image: ValueId,
    #[slot(coordinate_ty)]
    pub coordinate: ValueId,
    #[slot(operand_arguments_ty)]
    pub operand_arguments: Vec<ValueId>,
    #[attr(dialect = "spirv.image_operands")]
    pub image_operands: Option<Attribute<'a>>,
    pub image_ty: Type<'a>,
    pub coordinate_ty: Type<'a>,
    pub operand_arguments_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}
