#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ImageSampleImplicitLod`: Sample an image with an implicit level of detail.
///
/// An invocation will not execute a dynamic instance of this instruction
/// (X') until all invocations in its derivative group have executed all
/// dynamic instances that are program-ordered before X'.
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
/// Coordinate must be a scalar or vector of floating-point type. It
/// contains (u[, v] ... [, array layer]) as needed by the definition of
/// Sampled Image. It may be a vector larger than needed, but all unused
/// components appear after all used components.
///
/// Image Operands encodes what operands follow, as per Image Operands.
///
/// This instruction is only valid in the Fragment Execution Model. In
/// addition, it consumes an implicit derivative that can be affected by
/// code motion.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %result = spirv.ImageSampleImplicitLod %image, %coord :
///   !spirv.sampled_image<!spirv.image<f32, Cube, NoDepth, NonArrayed, SingleSampled, NeedSampler, Unknown>>,
///   vector<3xf32> -> vector<4xf32>
/// ```
#[mlir::op(
    "spirv.ImageSampleImplicitLod",
    verifier,
    format = "$sampled_image `,` $coordinate custom<ImageOperands>($image_operands) (`,` $operand_arguments^)? attr-dict `:` type($sampled_image) `,` type($coordinate) (`,` type($operand_arguments)^)? `->` type($result)",
    results(result),
    ods("image_operands" = C::Dialect("spirv.image_operands")),
    types(
        "sampled_image" = Tp::Dialect("spirv.sampled_image"),
        "coordinate" = Tp::Or(&[
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64)
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ])
        ]),
        "operand_arguments" = Tp::Or(&[
            Tp::NoneType,
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ),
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
            Tp::Float(FloatKind::F64),
            Tp::Float(FloatKind::BF16),
            Tp::Float(FloatKind::F8E4M3FN),
            Tp::Float(FloatKind::F8E5M2),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(1),
                        Some(Sign::Signless)
                    ),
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
                    Tp::Float(FloatKind::F64)
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ]),
            Tp::Dialect("spirv.ptr"),
            Tp::Dialect("spirv.array"),
            Tp::Dialect("spirv.rtarray"),
            Tp::Dialect("spirv.struct"),
            Tp::Dialect("spirv.coopmatrix"),
            Tp::Dialect("spirv.matrix"),
            Tp::Dialect("spirv.sampled_image"),
            Tp::Dialect("spirv.sampler"),
            Tp::Dialect("spirv.image"),
            Tp::Dialect("spirv.arm.tensor"),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64)
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ]),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::BF16),
                    Tp::Float(FloatKind::F8E4M3FN),
                    Tp::Float(FloatKind::F8E5M2)
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ])
        ]),
        "result" = Tp::Or(&[
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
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
                    )
                ])),
                Tp::NumElements(
                    Cmp::Eq,
                    4
                )
            ]),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64)
                ])),
                Tp::NumElements(
                    Cmp::Eq,
                    4
                )
            ])
        ])
    )
)]
pub struct ImageSampleImplicitLodOp<'a> {
    #[slot(sampled_image_ty)]
    pub sampled_image: ValueId,
    #[slot(coordinate_ty)]
    pub coordinate: ValueId,
    #[slot(operand_arguments_ty)]
    pub operand_arguments: Vec<ValueId>,
    #[attr(dialect = "spirv.image_operands")]
    pub image_operands: Option<Attribute<'a>>,
    pub sampled_image_ty: Type<'a>,
    pub coordinate_ty: Type<'a>,
    pub operand_arguments_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for ImageSampleImplicitLodOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::image_operands(ssa, op, 2, true, false, false)?;
            Ok(())
        })?;
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::image_ops(ssa, op)?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept imagesampleimplicitlod_accept_0 {
            input: r#"func.func @sample_implicit_lod(%arg0 : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %arg1 : vector<2xf32>) -> () {
  %0 = spirv.ImageSampleImplicitLod %arg0, %arg1 : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<2xf32> -> vector<4xf32>
  spirv.Return
}
"#,
            custom: r#"module {
  func.func @sample_implicit_lod(%arg0: !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %arg1: vector<2xf32>) {
    %0 = spirv.ImageSampleImplicitLod %arg0, %arg1  : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<2xf32> -> vector<4xf32>
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<2xf32>) -> (), sym_name = "sample_implicit_lod"}> ({
  ^bb0(%arg0: !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %arg1: vector<2xf32>):
    %0 = "spirv.ImageSampleImplicitLod"(%arg0, %arg1) : (!spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<2xf32>) -> vector<4xf32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify imagesampleimplicitlod_reject_verify_1 {
            input: r#"func.func @sample_implicit_lod_multi_sampled(%arg0 : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, MultiSampled, NeedSampler, Rgba8>>, %arg1 : vector<2xf32>) -> () {
  %0 = spirv.ImageSampleImplicitLod %arg0, %arg1 : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, MultiSampled, NeedSampler, Rgba8>>, vector<2xf32> -> vector<4xf32>
  spirv.Return
}
"#,
            error: r#"'spirv.ImageSampleImplicitLod' op failed to verify that the MS operand of the underlying image type must be SingleSampled"#,
        }
        reject_verify imagesampleimplicitlod_reject_verify_2 {
            input: r#"func.func @sample_implicit_lod_wrong_result(%arg0 : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %arg1 : vector<2xf32>) -> () {
  %0 = spirv.ImageSampleImplicitLod %arg0, %arg1 : !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<2xf32> -> vector<4xi32>
  spirv.Return
}
"#,
            error: r#"'spirv.ImageSampleImplicitLod' op failed to verify that the result component type must match the image sampled type"#,
        }
        reject_verify imagesampleimplicitlod_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<2xf32>) -> (), sym_name = "sample_implicit_lod"}> ({
  ^bb0(%arg0: !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %arg1: vector<2xf32>):
    %0 = "spirv.ImageSampleImplicitLod"(%arg0, %arg1, %arg0) : (!spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<2xf32>, !spirv.sampled_image<!spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>) -> vector<4xf32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"the Image Operands should encode what operands follow, as per Image Operands"#,
        }
        accept imagesampleimplicitlod_variant3_hand_cover_0 {
            input: r#"func.func @f(%s: !spirv.sampled_image<!spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %c: f32) -> vector<4xf32> {
  %0 = spirv.ImageSampleImplicitLod %s, %c ["Bias"], %c : !spirv.sampled_image<!spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, f32, f32 -> vector<4xf32>
  return %0 : vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !spirv.sampled_image<!spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %arg1: f32) -> vector<4xf32> {
    %0 = spirv.ImageSampleImplicitLod %arg0, %arg1 ["Bias"], %arg1 : !spirv.sampled_image<!spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, f32, f32 -> vector<4xf32>
    return %0 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.sampled_image<!spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, f32) -> vector<4xf32>, sym_name = "f"}> ({
  ^bb0(%arg0: !spirv.sampled_image<!spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %arg1: f32):
    %0 = "spirv.ImageSampleImplicitLod"(%arg0, %arg1, %arg1) <{image_operands = #spirv.image_operands<Bias>}> : (!spirv.sampled_image<!spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, f32, f32) -> vector<4xf32>
    "func.return"(%0) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
