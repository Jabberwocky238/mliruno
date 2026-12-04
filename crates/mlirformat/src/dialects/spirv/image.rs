#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Image`: Extract the image from a sampled image.
///
/// Result Type must be OpTypeImage.
///
/// Sampled Image must have type OpTypeSampledImage whose Image Type is the
/// same as Result Type.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.Image %1 : !spirv.sampled_image<!spirv.image<f32, Cube, NoDepth, NonArrayed, SingleSampled, NoSampler, Unknown>>
/// ```
#[mlir::op("spirv.Image", format = "$sampled_image attr-dict `:` type($sampled_image)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct ImageOp<'a> {
    #[slot(sampled_image_ty)]
    pub sampled_image: ValueId,
    pub sampled_image_ty: Type<'a>,
    #[dtype(el = sampled_image_ty)]
    pub result: Type<'a>,
}
