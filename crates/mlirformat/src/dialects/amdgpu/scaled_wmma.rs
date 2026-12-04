#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.scaled_wmma`: MLIR wrapper for scaled wmma instructions
///
/// The `amdgpu.scaled_wmma` op is an MLIR wrapper around intrinsics for scaled
/// `wmma` instructions. These instructions perform matrix multiplication with
/// per-block scaling of inputs, supporting fp4, fp6, and fp8 data formats.
///
/// The scale instructions support a block size of 16 or 32 and two tile sizes:
/// - 16x16x128 with mixed f8/f6/f4 formats (output: vector<8xf32>)
/// - 32x16x128 with f4 format only (output: vector<16xf32>)
///
/// Scale parameters (`scaleA`, `scaleB`) are small vectors of f8 scale values
/// (either f8E8M0FNU, or f8E4M3FN) that are packed into i32/i64 values during
/// lowering. Each lane can operate on 4 bytes (4 scale values), and the
/// number of scales required for each matrix is determined by:
///   num_scales_A = (M × K) / block_size
///   num_scales_B = (N × K) / block_size
///
/// The index attributes (`a_first_scale_lane`, `b_first_scale_lane`) select
/// which lane to start reading scale values from (0 or 16):
/// - For block size 32, 32 lanes across a single wave are used for the scale
/// values. If the number of scales (num_scales_A or num_scales_B) can fit
/// into half of the available lanes
/// (i.e., num_scales / scales_per_lane == 16 (num_lanes)),
/// then then first_scale_lane can be either 0 or 16. If all lanes are required
/// for storing the scale values (num_scales / scales_per_lane == 32 (num_lanes)),
/// then the first_scale_lane must be 0.
/// - For block size 16, the same rules apply as above except that there are 64
/// lanes across two waves that are used for the scale values. When
/// num_scales / scales_per_lane == 32 (num lanes), then 16 lanes from each wave are used.
/// first_scale_lane of 0 or 16 will decide which lanes are used for this. When
/// num_scales / scales_per_lane == 64 (num_lanes), then first_scale_lane must
/// be set to 0.
///
/// Example:
/// ```mlir
///   // 16x16x128: fp8 inputs
///   %0 = amdgpu.scaled_wmma 16x16x128 (%scaleVecA * %matA) * (%scaleVecB * %matB) + %matC
///     {a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32}
///     : vector<4xf8E8M0FNU>, vector<64xf8E4M3FN>,
///     vector<4xf8E8M0FNU>, vector<64xf8E4M3FN>, vector<8xf32>
///
///   // 32x16x128: fp4 inputs with different scale lanes
///   %1 = amdgpu.scaled_wmma 32x16x128 (%scaleVecD * %matD) * (%scaleVecE * %matE) + %matF
///     {a_first_scale_lane = 0 : i32, b_first_scale_lane = 16 : i32}
///     : vector<8xf8E4M3FN>, vector<128xf4E2M1FN>,
///     vector<8xf8E4M3FN>, vector<64xf4E2M1FN>, vector<16xf32>
/// ```
#[mlir::op(
    "amdgpu.scaled_wmma",
    format = "custom<MNKDimensionList>($m, $n, $k) ` ` `(` $scaleA `*` $sourceA `)` `*` `(` $scaleB `*` $sourceB `)` `+` $destC attr-dict `:` type($scaleA) `,` type($sourceA) `,` type($scaleB) `,` type($sourceB) `,` type($destC)",
    results(dest_d),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(operands = [
        K::Any,
        K::Any,
        K::Any,
        K::Vector,
        K::Vector
    ]),
    types(
        "sourceA" = Tp::Or(&[
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F8E5M2),
                    Tp::Float(FloatKind::F8E4M3FN)
                ])),
                Tp::NumElements(
                    Cmp::Eq,
                    64
                )
            ]),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F6E2M3FN),
                    Tp::Float(FloatKind::F6E3M2FN)
                ])),
                Tp::NumElements(
                    Cmp::Eq,
                    64
                )
            ]),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Float(FloatKind::F4E2M1FN)),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        64
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        128
                    )
                ])
            ])
        ]),
        "sourceB" = Tp::Or(&[
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F8E5M2),
                    Tp::Float(FloatKind::F8E4M3FN)
                ])),
                Tp::NumElements(
                    Cmp::Eq,
                    64
                )
            ]),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F6E2M3FN),
                    Tp::Float(FloatKind::F6E3M2FN)
                ])),
                Tp::NumElements(
                    Cmp::Eq,
                    64
                )
            ]),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Float(FloatKind::F4E2M1FN)),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        64
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        128
                    )
                ])
            ])
        ]),
        "destC" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Float(FloatKind::F32)),
            Tp::Or(&[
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
        "scaleA" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Float(FloatKind::F8E8M0FNU),
                Tp::Float(FloatKind::F8E4M3FN)
            ])),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    4
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                )
            ])
        ]),
        "scaleB" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Float(FloatKind::F8E8M0FNU),
                Tp::Float(FloatKind::F8E4M3FN)
            ])),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    4
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                )
            ])
        ]),
        "destD" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Float(FloatKind::F32)),
            Tp::Or(&[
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
    ),
    matches("all of {destC, destD} have same type" = Same(
        What::Type,
        &[
            "destC",
            "destD"
        ]
    ))
)]
pub struct ScaledWMMAOp<'a> {
    #[slot(source_a_ty, name = "sourceA")]
    pub source_a: ValueId,
    #[slot(source_b_ty, name = "sourceB")]
    pub source_b: ValueId,
    #[slot(dest_d, name = "destC")]
    pub dest_c: ValueId,
    #[slot(scale_a_ty, name = "scaleA")]
    pub scale_a: ValueId,
    #[slot(scale_b_ty, name = "scaleB")]
    pub scale_b: ValueId,
    #[attr(int = "i32")]
    pub m: Attribute<'a>,
    #[attr(int = "i32")]
    pub n: Attribute<'a>,
    #[attr(int = "i32")]
    pub k: Attribute<'a>,
    #[attr(int = "i32")]
    pub a_first_scale_lane: Attribute<'a>,
    #[attr(int = "i32")]
    pub b_first_scale_lane: Attribute<'a>,
    pub source_a_ty: Type<'a>,
    pub source_b_ty: Type<'a>,
    pub scale_a_ty: Type<'a>,
    pub scale_b_ty: Type<'a>,
    pub dest_d: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept scaled_wmma_doc {
            input: r#"func.func @f(%scaleVecA: vector<4xf8E8M0FNU>, %matA: vector<64xf8E4M3FN>, %scaleVecB: vector<4xf8E8M0FNU>, %matB: vector<64xf8E4M3FN>, %matC: vector<8xf32>, %scaleVecD: vector<8xf8E4M3FN>, %matD: vector<128xf4E2M1FN>, %scaleVecE: vector<8xf8E4M3FN>, %matE: vector<64xf4E2M1FN>, %matF: vector<16xf32>) {
    // 16x16x128: fp8 inputs
    %0 = amdgpu.scaled_wmma 16x16x128 (%scaleVecA * %matA) * (%scaleVecB * %matB) + %matC
      {a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32}
      : vector<4xf8E8M0FNU>, vector<64xf8E4M3FN>,
      vector<4xf8E8M0FNU>, vector<64xf8E4M3FN>, vector<8xf32>

    // 32x16x128: fp4 inputs with different scale lanes
    %1 = amdgpu.scaled_wmma 32x16x128 (%scaleVecD * %matD) * (%scaleVecE * %matE) + %matF
      {a_first_scale_lane = 0 : i32, b_first_scale_lane = 16 : i32}
      : vector<8xf8E4M3FN>, vector<128xf4E2M1FN>,
      vector<8xf8E4M3FN>, vector<64xf4E2M1FN>, vector<16xf32>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: vector<4xf8E8M0FNU>, %arg1: vector<64xf8E4M3FN>, %arg2: vector<4xf8E8M0FNU>, %arg3: vector<64xf8E4M3FN>, %arg4: vector<8xf32>, %arg5: vector<8xf8E4M3FN>, %arg6: vector<128xf4E2M1FN>, %arg7: vector<8xf8E4M3FN>, %arg8: vector<64xf4E2M1FN>, %arg9: vector<16xf32>) {
    %0 = amdgpu.scaled_wmma 16x16x128 (%arg0 * %arg1) * (%arg2 * %arg3) + %arg4 {a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32} : vector<4xf8E8M0FNU>, vector<64xf8E4M3FN>, vector<4xf8E8M0FNU>, vector<64xf8E4M3FN>, vector<8xf32>
    %1 = amdgpu.scaled_wmma 32x16x128 (%arg5 * %arg6) * (%arg7 * %arg8) + %arg9 {a_first_scale_lane = 0 : i32, b_first_scale_lane = 16 : i32} : vector<8xf8E4M3FN>, vector<128xf4E2M1FN>, vector<8xf8E4M3FN>, vector<64xf4E2M1FN>, vector<16xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf8E8M0FNU>, vector<64xf8E4M3FN>, vector<4xf8E8M0FNU>, vector<64xf8E4M3FN>, vector<8xf32>, vector<8xf8E4M3FN>, vector<128xf4E2M1FN>, vector<8xf8E4M3FN>, vector<64xf4E2M1FN>, vector<16xf32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<4xf8E8M0FNU>, %arg1: vector<64xf8E4M3FN>, %arg2: vector<4xf8E8M0FNU>, %arg3: vector<64xf8E4M3FN>, %arg4: vector<8xf32>, %arg5: vector<8xf8E4M3FN>, %arg6: vector<128xf4E2M1FN>, %arg7: vector<8xf8E4M3FN>, %arg8: vector<64xf4E2M1FN>, %arg9: vector<16xf32>):
    %0 = "amdgpu.scaled_wmma"(%arg1, %arg3, %arg4, %arg0, %arg2) <{a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32, k = 128 : i32, m = 16 : i32, n = 16 : i32}> : (vector<64xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf32>, vector<4xf8E8M0FNU>, vector<4xf8E8M0FNU>) -> vector<8xf32>
    %1 = "amdgpu.scaled_wmma"(%arg6, %arg8, %arg9, %arg5, %arg7) <{a_first_scale_lane = 0 : i32, b_first_scale_lane = 16 : i32, k = 128 : i32, m = 32 : i32, n = 16 : i32}> : (vector<128xf4E2M1FN>, vector<64xf4E2M1FN>, vector<16xf32>, vector<8xf8E4M3FN>, vector<8xf8E4M3FN>) -> vector<16xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
