#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.SampledImage`: Create a sampled image, containing both a sampler and an image.
///
/// Result Type must be OpTypeSampledImage whose Image Type is the same as
/// the type of the Image operand.
///
/// Image must be an object whose type is an OpTypeImage, whose Sampled
/// operand is 0 or 1. The Dim operand of the underlying OpTypeImage must
/// not be SubpassData. Additionally, starting with version 1.6, the Dim
/// operand must not be Buffer.
///
/// Sampler must be an object of a type made by OpTypeSampler.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.SampledImage %image, %sampler : !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>, !spirv.sampler -> !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>>
/// ```
#[mlir::op("spirv.SampledImage", format = "$image `,` $sampler attr-dict `:` type($image) `,` type($sampler) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct SampledImageOp<'a> {
    #[slot(image_ty)]
    pub image: ValueId,
    #[slot(sampler_ty)]
    pub sampler: ValueId,
    #[dtype(el = result)]
    pub image_ty: Type<'a>,
    pub sampler_ty: Type<'a>,
    pub result: Type<'a>,
}
