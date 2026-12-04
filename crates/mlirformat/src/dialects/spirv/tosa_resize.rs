#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Resize`: Resize operation, supports various resize/upsample modes.
///
/// Resizes a tensor. Resize is only allowed in the H and W dimensions, given the input
/// shape = [N,H,W,C].
///
/// The height dimension (H) is scaled by factor ($ scale_y_n/scale_y_d $). The width
/// dimension (W) is scaled by factor ($ scale_x_n/scale_x_d $).
///
/// The NearestNeighbor mode returns the value of the input tensor closest to
/// the calculated sample position for both floating-point and integer data
/// formats.
///
/// Floating-point Bilinear mode returns a bilinearly interpolated output value
/// based on the four closest input sample positions.
///
/// For integer Bilinear interpolation mode, the output value must be scaled by
/// $ 1/(scale_y_n * scale_x_n) $ in a following operation to complete the
/// interpolation (for example with a rescale operator).
///
/// The output dimensions can be derived from the input dimensions by inverting
/// the scale. The [border_y, border_x] values adjust the output size to allow
/// fractional sampling beyond integer input position (H - 1,W - 1).
///
/// The limit MAX_SCALE=256 is applied to each scale ratio after reduction of the
/// ratio. Individual scale numerator and denominator values are allowed to be
/// larger than MAX_SCALE.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_resize
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_resize
///
/// #### Example:
/// ```mlir
/// %4 = spirv.Tosa.Resize mode = <NearestNeighbor>, %input, %scale, %offset, %border : !spirv.arm.tensor<1x1x31x55xi8>, !spirv.arm.tensor<4xi32>, !spirv.arm.tensor<2xi32>, !spirv.arm.tensor<2xi32> -> !spirv.arm.tensor<1x1x278x55xi8>
/// %4 = spirv.Tosa.Resize mode = <Bilinear>, %input, %scale, %offset, %border : !spirv.arm.tensor<1x48x33x63xf32>, !spirv.arm.tensor<4xi32>, !spirv.arm.tensor<2xi32>, !spirv.arm.tensor<2xi32> -> !spirv.arm.tensor<1x753x297x63xf32>
/// ```
///
/// The resize tensors are ordered as
/// `%scale = [scale_y_n, scale_y_d, scale_x_n, scale_x_d]`,
/// `%offset = [offset_y, offset_x]`, and `%border = [border_y, border_x]`;
/// for example, `%scale = [2, 1, 3, 2]` means "double height and scale width
/// by 3/2".
#[mlir::op(
    "spirv.Tosa.Resize",
    format = "`mode` `=` $mode `,` $input `,` $scale `,` $offset `,` $border attr-dict `:` qualified(type($input)) `,` qualified(type($scale)) `,` qualified(type($offset)) `,` qualified(type($border)) `->` qualified(type($output))",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("mode" = C::DialectCases(
        "spirv.tosa_ext_resize_mode_type",
        Pick::OneOf(&[
            "NearestNeighbor",
            "Bilinear"
        ])
    )),
    types(
        "input" = Tp::And(&[
            Tp::Dialect("spirv.arm.tensor"),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                4
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(8),
                    None
                ),
                Tp::Int(
                    Some(16),
                    None
                ),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::BF16)
            ]))
        ]),
        "scale" = Tp::And(&[
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            )
        ]),
        "offset" = Tp::And(&[
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            )
        ]),
        "border" = Tp::And(&[
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            )
        ]),
        "output" = Tp::And(&[
            Tp::Dialect("spirv.arm.tensor"),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                4
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(8),
                    None
                ),
                Tp::Int(
                    Some(16),
                    None
                ),
                Tp::Int(
                    Some(32),
                    None
                ),
                Tp::Int(
                    Some(64),
                    None
                ),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::BF16)
            ]))
        ])
    )
)]
pub struct TosaResizeOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[slot(offset_ty)]
    pub offset: ValueId,
    #[slot(border_ty)]
    pub border: ValueId,
    #[attr(dialect = "spirv.tosa_ext_resize_mode_type")]
    pub mode: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub scale_ty: Type<'a>,
    pub offset_ty: Type<'a>,
    pub border_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_resize_doc {
            input: r#"spirv.ARM.Graph @g(%input: !spirv.arm.tensor<1x1x31x55xi8>, %scale: !spirv.arm.tensor<4xi32>, %offset: !spirv.arm.tensor<2xi32>, %border: !spirv.arm.tensor<2xi32>) -> !spirv.arm.tensor<1x1x278x55xi8> {
  %4 = spirv.Tosa.Resize mode = <NearestNeighbor>, %input, %scale, %offset, %border : !spirv.arm.tensor<1x1x31x55xi8>, !spirv.arm.tensor<4xi32>, !spirv.arm.tensor<2xi32>, !spirv.arm.tensor<2xi32> -> !spirv.arm.tensor<1x1x278x55xi8>
  spirv.ARM.GraphOutputs %4 : !spirv.arm.tensor<1x1x278x55xi8>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<1x1x31x55xi8>, %arg1: !spirv.arm.tensor<4xi32>, %arg2: !spirv.arm.tensor<2xi32>, %arg3: !spirv.arm.tensor<2xi32>) -> !spirv.arm.tensor<1x1x278x55xi8> {
    %0 = spirv.Tosa.Resize mode = <NearestNeighbor>, %arg0, %arg1, %arg2, %arg3 : !spirv.arm.tensor<1x1x31x55xi8>, !spirv.arm.tensor<4xi32>, !spirv.arm.tensor<2xi32>, !spirv.arm.tensor<2xi32> -> !spirv.arm.tensor<1x1x278x55xi8>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<1x1x278x55xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<1x1x31x55xi8>, !spirv.arm.tensor<4xi32>, !spirv.arm.tensor<2xi32>, !spirv.arm.tensor<2xi32>) -> !spirv.arm.tensor<1x1x278x55xi8>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<1x1x31x55xi8>, %arg1: !spirv.arm.tensor<4xi32>, %arg2: !spirv.arm.tensor<2xi32>, %arg3: !spirv.arm.tensor<2xi32>):
    %0 = "spirv.Tosa.Resize"(%arg0, %arg1, %arg2, %arg3) <{mode = #spirv.tosa_ext_resize_mode_type<NearestNeighbor>}> : (!spirv.arm.tensor<1x1x31x55xi8>, !spirv.arm.tensor<4xi32>, !spirv.arm.tensor<2xi32>, !spirv.arm.tensor<2xi32>) -> !spirv.arm.tensor<1x1x278x55xi8>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<1x1x278x55xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
