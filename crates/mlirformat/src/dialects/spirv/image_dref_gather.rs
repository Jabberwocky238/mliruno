#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ImageDrefGather`: Gathers the requested depth-comparison from four texels.
///
/// Result Type must be a vector of four components of floating-point type
/// or integer type. Its components must be the same as Sampled Type of the
/// underlying OpTypeImage (unless that underlying Sampled Type is
/// OpTypeVoid). It has one component per gathered texel.
///
/// Sampled Image must be an object whose type is OpTypeSampledImage. Its
/// OpTypeImage must have a Dim of 2D, Cube, or Rect. The MS operand of the
/// underlying OpTypeImage must be 0.
///
/// Coordinate must be a scalar or vector of floating-point type. It
/// contains (u[, v] ... [, array layer]) as needed by the definition of
/// Sampled Image.
///
/// Dref is the depth-comparison reference value. It must be a 32-bit
/// floating-point type scalar.
///
/// Image Operands encodes what operands follow, as per Image Operands.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.ImageDrefGather %1, %2, %3 : !spirv.sampled_image<!spirv.image<i32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>>, vector<4xf32>, f32 -> vector<4xi32>
/// %0 = spirv.ImageDrefGather %1, %2, %3 ["NonPrivateTexel"] : !spirv.sampled_image<!spirv.image<i32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>>, vector<4xf32>, f32 -> vector<4xi32>
/// ```
#[mlir::op("spirv.ImageDrefGather", format = "$sampled_image `,` $coordinate `,` $dref custom<ImageOperands>($image_operands) ( `,` $operand_arguments^)? attr-dict `:` type($sampled_image) `,` type($coordinate) `,` type($dref) ( `,` type($operand_arguments)^)? `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("image_operands" = C::Dialect("spirv.image_operands")))]
pub struct ImageDrefGatherOp<'a> {
    #[slot(sampled_image_ty)]
    pub sampled_image: ValueId,
    #[slot(coordinate_ty)]
    pub coordinate: ValueId,
    #[slot(dref_ty)]
    pub dref: ValueId,
    #[slot(operand_arguments_ty)]
    pub operand_arguments: Vec<ValueId>,
    #[attr(dialect = "spirv.image_operands")]
    pub image_operands: Option<Attribute<'a>>,
    pub sampled_image_ty: Type<'a>,
    pub coordinate_ty: Type<'a>,
    #[dtype(is = f32)]
    pub dref_ty: Type<'a>,
    pub operand_arguments_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}
