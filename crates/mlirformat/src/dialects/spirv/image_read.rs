#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ImageRead`: Read a texel from an image without a sampler.
///
/// Result Type must be a scalar or vector of floating-point type or integer
/// type. It must be a scalar or vector with component type the same as Sampled
/// Type of the OpTypeImage (unless that Sampled Type is OpTypeVoid).
///
/// Image must be an object whose type is OpTypeImage with a Sampled operand of
/// 0 or 2. If the Arrayed operand is 1, then additional capabilities may be
/// required; e.g., ImageCubeArray, or ImageMSArray.
///
/// Coordinate must be a scalar or vector of floating-point type or integer
/// type. It contains non-normalized texel coordinates (u[, v] ... [, array
/// layer]) as needed by the definition of Image. See the client API
/// specification for handling of coordinates outside the image.
///
/// If the Image Dim operand is SubpassData, Coordinate is relative to the
/// current fragment location. See the client API specification for more detail
/// on how these coordinates are applied.
///
/// If the Image Dim operand is not SubpassData, the Image Format must not be
/// Unknown, unless the StorageImageReadWithoutFormat Capability was declared.
///
/// Image Operands encodes what operands follow, as per Image Operands.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.ImageRead %1, %2 : !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, R32f>, vector<2xsi32> -> vector<4xf32>
/// ```
#[mlir::op("spirv.ImageRead", format = "$image `,` $coordinate custom<ImageOperands>($image_operands) ( `,` $operand_arguments^)? attr-dict `:` type($image) `,` type($coordinate) ( `,` type($operand_arguments)^)? `->` type($result)", results(result), ods("image_operands" = C::Dialect("spirv.image_operands")))]
pub struct ImageReadOp<'a> {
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
