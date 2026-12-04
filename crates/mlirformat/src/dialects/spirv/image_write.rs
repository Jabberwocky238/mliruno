#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ImageWrite`: Write a texel to an image without a sampler.
///
/// Image must be an object whose type is OpTypeImage with a Sampled operand
/// of 0 or 2. If the Arrayed operand is 1, then additional capabilities may
/// be required; e.g., ImageCubeArray, or ImageMSArray. Its Dim operand
/// must not be SubpassData.
///
/// Coordinate must be a scalar or vector of floating-point type or integer
/// type. It contains non-normalized texel coordinates (u[, v] ... [, array
/// layer]) as needed by the definition of Image. See the client API
/// specification for handling of coordinates outside the image.
///
/// Texel is the data to write. It must be a scalar or vector with component
/// type the same as Sampled Type of the OpTypeImage (unless that Sampled
/// Type is OpTypeVoid).
///
/// The Image Format must not be Unknown, unless the
/// StorageImageWriteWithoutFormat Capability was declared.
///
/// Image Operands encodes what operands follow, as per Image Operands.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// spirv.ImageWrite %0, %1, %2 : !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Rgba16>, vector<2xsi32>, vector<4xf32>
/// ```
#[mlir::op("spirv.ImageWrite", format = "$image `,` $coordinate `,` $texel custom<ImageOperands>($image_operands) ( `,` $operand_arguments^)? attr-dict `:` type($image) `,` type($coordinate) `,` type($texel) ( `,` type($operand_arguments)^)?", ods("image_operands" = C::Dialect("spirv.image_operands")))]
pub struct ImageWriteOp<'a> {
    #[slot(image_ty)]
    pub image: ValueId,
    #[slot(coordinate_ty)]
    pub coordinate: ValueId,
    #[slot(texel_ty)]
    pub texel: ValueId,
    #[slot(operand_arguments_ty)]
    pub operand_arguments: Vec<ValueId>,
    #[attr(dialect = "spirv.image_operands")]
    pub image_operands: Option<Attribute<'a>>,
    pub image_ty: Type<'a>,
    pub coordinate_ty: Type<'a>,
    pub texel_ty: Type<'a>,
    pub operand_arguments_ty: Vec<Type<'a>>,
}
