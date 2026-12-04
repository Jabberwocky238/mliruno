#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ImageSampleExplicitLod`: Sample an image using an explicit level of detail.
///
/// Result Type must be a vector of four components of floating-point type
/// or integer type. Its components must be the same as Sampled Type of the
/// underlying OpTypeImage (unless that underlying Sampled Type is
/// OpTypeVoid).
///
/// Sampled Image must be an object whose type is OpTypeSampledImage. Its
/// OpTypeImage must not have a Dim of Buffer. The MS operand of the
/// underlying OpTypeImage must be 0.
///
/// Coordinate must be a scalar or vector of floating-point type or integer
/// type. It contains (u[, v] ... [, array layer]) as needed by the
/// definition of Sampled Image. Unless the Kernel capability is declared,
/// it must be floating point. It may be a vector larger than needed, but
/// all unused components appear after all used components.
///
/// Image Operands encodes what operands follow, as per Image Operands.
/// Either Lod or Grad image operands must be present.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %result = spirv.ImageSampleExplicitLod %image, %coord ["Lod"](%lod) :
///   !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>>,
///   vector<2xf32> (f32) -> vector<4xf32>
/// ```
#[mlir::op("spirv.ImageSampleExplicitLod", format = "$sampled_image `,` $coordinate custom<ImageOperands>($image_operands) ( `,` $operand_arguments^)? attr-dict `:` type($sampled_image) `,` type($coordinate) ( `,` type($operand_arguments)^)? `->` type($result)", results(result), ods("image_operands" = C::Dialect("spirv.image_operands")))]
pub struct ImageSampleExplicitLodOp<'a> {
    #[slot(sampled_image_ty)]
    pub sampled_image: ValueId,
    #[slot(coordinate_ty)]
    pub coordinate: ValueId,
    #[slot(operand_arguments_ty)]
    pub operand_arguments: Vec<ValueId>,
    #[attr(dialect = "spirv.image_operands")]
    pub image_operands: Attribute<'a>,
    pub sampled_image_ty: Type<'a>,
    pub coordinate_ty: Type<'a>,
    pub operand_arguments_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept imagesampleexplicitlod_accept_0 {
            input: r#"func.func @sample_explicit_lod(%arg0 : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %arg1 : vector<2xf32>, %arg2 : f32) -> () {
  %0 = spirv.ImageSampleExplicitLod %arg0, %arg1 ["Lod"], %arg2 : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<2xf32>, f32 -> vector<4xf32>
  spirv.Return
}
"#,
            custom: r#"module {
  func.func @sample_explicit_lod(%arg0: !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %arg1: vector<2xf32>, %arg2: f32) {
    %0 = spirv.ImageSampleExplicitLod %arg0, %arg1 ["Lod"], %arg2 : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<2xf32>, f32 -> vector<4xf32>
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<2xf32>, f32) -> (), sym_name = "sample_explicit_lod"}> ({
  ^bb0(%arg0: !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %arg1: vector<2xf32>, %arg2: f32):
    %0 = "spirv.ImageSampleExplicitLod"(%arg0, %arg1, %arg2) <{image_operands = #spirv.image_operands<Lod>}> : (!spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<2xf32>, f32) -> vector<4xf32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify imagesampleexplicitlod_reject_verify_1 {
            input: r#"func.func @sample_explicit_lod_no_lod(%arg0 : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %arg1 : vector<2xf32>, %arg2 : f32) -> () {
  %0 = spirv.ImageSampleExplicitLod %arg0, %arg1 ["Bias"], %arg2 : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<2xf32>, f32 -> vector<4xf32>
  spirv.Return
}
"#,
            error: r#"'spirv.ImageSampleExplicitLod' op failed to verify that either Lod or Grad image operands must be present"#,
        }
        reject_verify imagesampleexplicitlod_reject_verify_2 {
            input: r#"func.func @sample_explicit_lod_multi_sampled(%arg0 : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, MultiSampled, NeedSampler, Rgba8>>, %arg1 : vector<2xf32>, %arg2 : f32) -> () {
  %0 = spirv.ImageSampleExplicitLod %arg0, %arg1 ["Lod"], %arg2 : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, MultiSampled, NeedSampler, Rgba8>>, vector<2xf32>, f32 -> vector<4xf32>
  spirv.Return
}
"#,
            error: r#"'spirv.ImageSampleExplicitLod' op failed to verify that the MS operand of the underlying image type must be SingleSampled"#,
        }
        reject_verify imagesampleexplicitlod_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<2xf32>, f32) -> (), sym_name = "sample_explicit_lod"}> ({
  ^bb0(%arg0: !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %arg1: vector<2xf32>, %arg2: f32):
    %0 = "spirv.ImageSampleExplicitLod"(%arg0, %arg1) <{image_operands = #spirv.image_operands<Lod>}> : (!spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<2xf32>) -> vector<4xf32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"Lod operand requires 1 argument"#,
        }
    }
}
