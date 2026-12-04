#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.scaled_mfma`: MLIR wrapper for CDNA scaled mfma instructions
///
/// The `amdgpu.scaled_mfma` op is an MLIR wrapper around intrinsics
/// for various scaled versions of `mfma` instructions in the CDNA architecture, which
/// perform multiple outer products in order to allow fast matrix multiplication.
///
/// The wrapper will select an appropriate `mfma` instruction, if one is available,
/// based on the provided `m`, `k`, `n`, and `nBlks` attributes, along with the
/// types of the source and destination arguments.
///
/// Note, this wrapper allows specifying `vector<4Kxi8>` arguments to MFMA
/// intrinsics that take an integer type of width `4K`. For example,
/// one can provide a `vector<4xi8>` as an argument to an MFMA instruction that
/// logically takes 4 i8s but whose intrinsics are specified to take an i32.
/// In these cases, the bytes in the vector will be concatenated in little-endian
/// order (that is, v[0] will go to arg[7:0], v[1] to arg[15:8] and so on).
///
/// This wrapper takes inspiration from `amdgpu.mfma`, but has some key differences:
/// - `amdgpu.scaled_mfma` operates on fp4 (f4E2M1FN), fp6 (f6E2M3FN and f6E3M2FN) and
///   fp8 (f8E4M3FN and f8E5M2) types using either M=N=16, K=128 or M=N=32, K=64 as
///   their tile size.
/// - `amdgpu.scaled_mfma` does not support broadcasting. So, `cbsz`, `abid`, and `blgp`
///   are omitted from this wrapper.
/// - The `negateA`, `negateB`, and `negateC` flags in `amdgpu.mfma` are only supported
///   for double-precision operations on gfx94x and so are not included here.
///
/// Example:
/// ```mlir
///   %0 = amdgpu.scaled_mfma 32x32x64 (%arg0[0] * %arg1) * (%arg0[1] * %arg1) + %arg2
///     : vector<4xf8E8M0FNU>, vector<32xf6E2M3FN>, f8E8M0FNU, vector<32xf6E2M3FN>, vector<16xf32>
/// ```
#[mlir::op(
    "amdgpu.scaled_mfma",
    format = "custom<MNKDimensionList>($m, $n, $k) ` ` `(` $scalesA `[` $scalesIdxA `]` `*` $sourceA `)` `*` `(` $scalesB `[` $scalesIdxB `]` `*` $sourceB `)` `+` $destC attr-dict `:` type($scalesA) `,` type($sourceA) `,` type($scalesB) `,` type($sourceB) `,` type($destC)",
    results(dest_d),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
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
                    32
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
                    Tp::Float(FloatKind::F6E3M2FN),
                    Tp::Float(FloatKind::F4E2M1FN)
                ])),
                Tp::NumElements(
                    Cmp::Eq,
                    32
                )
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
                    32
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
                    Tp::Float(FloatKind::F6E3M2FN),
                    Tp::Float(FloatKind::F4E2M1FN)
                ])),
                Tp::NumElements(
                    Cmp::Eq,
                    32
                )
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
                    4
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    16
                )
            ])
        ]),
        "scalesA" = Tp::Or(&[
            Tp::Float(FloatKind::F8E8M0FNU),
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Float(FloatKind::F8E8M0FNU)),
                Tp::NumElements(
                    Cmp::Eq,
                    4
                )
            ])
        ]),
        "scalesB" = Tp::Or(&[
            Tp::Float(FloatKind::F8E8M0FNU),
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Float(FloatKind::F8E8M0FNU)),
                Tp::NumElements(
                    Cmp::Eq,
                    4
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
                    4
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
pub struct ScaledMFMAOp<'a> {
    #[slot(source_a_ty, name = "sourceA")]
    pub source_a: ValueId,
    #[slot(source_b_ty, name = "sourceB")]
    pub source_b: ValueId,
    #[slot(dest_d, name = "destC")]
    pub dest_c: ValueId,
    #[slot(scales_a_ty, name = "scalesA")]
    pub scales_a: ValueId,
    #[slot(scales_b_ty, name = "scalesB")]
    pub scales_b: ValueId,
    #[attr(int = "i32")]
    pub m: Attribute<'a>,
    #[attr(int = "i32")]
    pub n: Attribute<'a>,
    #[attr(int = "i32")]
    pub k: Attribute<'a>,
    #[attr(name = "scalesIdxA", int = "i32")]
    pub scales_idx_a: Attribute<'a>,
    #[attr(name = "scalesIdxB", int = "i32")]
    pub scales_idx_b: Attribute<'a>,
    pub source_a_ty: Type<'a>,
    pub source_b_ty: Type<'a>,
    pub scales_a_ty: Type<'a>,
    pub scales_b_ty: Type<'a>,
    pub dest_d: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept scaled_mfma_accept_0 {
            input: r#"func.func @scaled_mfma_exactly_4(%opA: vector<32xf4E2M1FN>, %opB: vector<32xf4E2M1FN>, %scalesA: vector<4xf8E8M0FNU>, %scalesB: vector<4xf8E8M0FNU>) -> vector<4xf32> {
  %cst_0 = arith.constant dense<0.000000e+00> : vector<4xf32>
  %cst_1 = arith.constant dense<5.877470e-39> : vector<4xf8E8M0FNU>
  %scaleA = vector.extract %scalesA[0] : f8E8M0FNU from vector<4xf8E8M0FNU>
  %sA = vector.insert %scaleA, %cst_1 [0] : f8E8M0FNU into vector<4xf8E8M0FNU>
  %scaleB = vector.extract %scalesB[1] : f8E8M0FNU from vector<4xf8E8M0FNU>
  %sB = vector.insert %scaleB, %cst_1 [0] : f8E8M0FNU into vector<4xf8E8M0FNU>
  %res_0 = amdgpu.scaled_mfma 16x16x128 (%sA[0] * %opA) * (%sB[0] * %opB) + %cst_0 : vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, vector<4xf32>
  return %res_0 : vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @scaled_mfma_exactly_4(%arg0: vector<32xf4E2M1FN>, %arg1: vector<32xf4E2M1FN>, %arg2: vector<4xf8E8M0FNU>, %arg3: vector<4xf8E8M0FNU>) -> vector<4xf32> {
    %cst = arith.constant dense<0.000000e+00> : vector<4xf32>
    %cst_0 = arith.constant dense<5.877470e-39> : vector<4xf8E8M0FNU>
    %0 = vector.extract %arg2[0] : f8E8M0FNU from vector<4xf8E8M0FNU>
    %1 = vector.insert %0, %cst_0 [0] : f8E8M0FNU into vector<4xf8E8M0FNU>
    %2 = vector.extract %arg3[1] : f8E8M0FNU from vector<4xf8E8M0FNU>
    %3 = vector.insert %2, %cst_0 [0] : f8E8M0FNU into vector<4xf8E8M0FNU>
    %4 = amdgpu.scaled_mfma 16x16x128 (%1[0] * %arg0) * (%3[0] * %arg1) + %cst : vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, vector<4xf32>
    return %4 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<32xf4E2M1FN>, vector<32xf4E2M1FN>, vector<4xf8E8M0FNU>, vector<4xf8E8M0FNU>) -> vector<4xf32>, sym_name = "scaled_mfma_exactly_4"}> ({
  ^bb0(%arg0: vector<32xf4E2M1FN>, %arg1: vector<32xf4E2M1FN>, %arg2: vector<4xf8E8M0FNU>, %arg3: vector<4xf8E8M0FNU>):
    %0 = "arith.constant"() <{value = dense<0.000000e+00> : vector<4xf32>}> : () -> vector<4xf32>
    %1 = "arith.constant"() <{value = dense<5.877470e-39> : vector<4xf8E8M0FNU>}> : () -> vector<4xf8E8M0FNU>
    %2 = "vector.extract"(%arg2) <{static_position = array<i64: 0>}> : (vector<4xf8E8M0FNU>) -> f8E8M0FNU
    %3 = "vector.insert"(%2, %1) <{static_position = array<i64: 0>}> : (f8E8M0FNU, vector<4xf8E8M0FNU>) -> vector<4xf8E8M0FNU>
    %4 = "vector.extract"(%arg3) <{static_position = array<i64: 1>}> : (vector<4xf8E8M0FNU>) -> f8E8M0FNU
    %5 = "vector.insert"(%4, %1) <{static_position = array<i64: 0>}> : (f8E8M0FNU, vector<4xf8E8M0FNU>) -> vector<4xf8E8M0FNU>
    %6 = "amdgpu.scaled_mfma"(%arg0, %arg1, %0, %3, %5) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, scalesIdxA = 0 : i32, scalesIdxB = 0 : i32}> : (vector<32xf4E2M1FN>, vector<32xf4E2M1FN>, vector<4xf32>, vector<4xf8E8M0FNU>, vector<4xf8E8M0FNU>) -> vector<4xf32>
    "func.return"(%6) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept scaled_mfma_accept_1 {
            input: r#"func.func @scaled_mfma_less_than_4(%opA: vector<32xf4E2M1FN>, %opB: vector<32xf4E2M1FN>, %scalesA: vector<2xf8E8M0FNU>, %scalesB: vector<2xf8E8M0FNU>) -> vector<4xf32> {
  %cst_0 = arith.constant dense<0.000000e+00> : vector<4xf32>
  %cst_1 = arith.constant dense<5.877470e-39> : vector<4xf8E8M0FNU>
  %scaleA = vector.extract %scalesA[0] : f8E8M0FNU from vector<2xf8E8M0FNU>
  %sA = vector.insert %scaleA, %cst_1 [0] : f8E8M0FNU into vector<4xf8E8M0FNU>
  %scaleB = vector.extract %scalesB[1] : f8E8M0FNU from vector<2xf8E8M0FNU>
  %sB = vector.insert %scaleB, %cst_1 [0] : f8E8M0FNU into vector<4xf8E8M0FNU>
  %res_0 = amdgpu.scaled_mfma 16x16x128 (%sA[0] * %opA) * (%sB[0] * %opB) + %cst_0 : vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, vector<4xf32>
  return %res_0 : vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @scaled_mfma_less_than_4(%arg0: vector<32xf4E2M1FN>, %arg1: vector<32xf4E2M1FN>, %arg2: vector<2xf8E8M0FNU>, %arg3: vector<2xf8E8M0FNU>) -> vector<4xf32> {
    %cst = arith.constant dense<0.000000e+00> : vector<4xf32>
    %cst_0 = arith.constant dense<5.877470e-39> : vector<4xf8E8M0FNU>
    %0 = vector.extract %arg2[0] : f8E8M0FNU from vector<2xf8E8M0FNU>
    %1 = vector.insert %0, %cst_0 [0] : f8E8M0FNU into vector<4xf8E8M0FNU>
    %2 = vector.extract %arg3[1] : f8E8M0FNU from vector<2xf8E8M0FNU>
    %3 = vector.insert %2, %cst_0 [0] : f8E8M0FNU into vector<4xf8E8M0FNU>
    %4 = amdgpu.scaled_mfma 16x16x128 (%1[0] * %arg0) * (%3[0] * %arg1) + %cst : vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, vector<4xf32>
    return %4 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<32xf4E2M1FN>, vector<32xf4E2M1FN>, vector<2xf8E8M0FNU>, vector<2xf8E8M0FNU>) -> vector<4xf32>, sym_name = "scaled_mfma_less_than_4"}> ({
  ^bb0(%arg0: vector<32xf4E2M1FN>, %arg1: vector<32xf4E2M1FN>, %arg2: vector<2xf8E8M0FNU>, %arg3: vector<2xf8E8M0FNU>):
    %0 = "arith.constant"() <{value = dense<0.000000e+00> : vector<4xf32>}> : () -> vector<4xf32>
    %1 = "arith.constant"() <{value = dense<5.877470e-39> : vector<4xf8E8M0FNU>}> : () -> vector<4xf8E8M0FNU>
    %2 = "vector.extract"(%arg2) <{static_position = array<i64: 0>}> : (vector<2xf8E8M0FNU>) -> f8E8M0FNU
    %3 = "vector.insert"(%2, %1) <{static_position = array<i64: 0>}> : (f8E8M0FNU, vector<4xf8E8M0FNU>) -> vector<4xf8E8M0FNU>
    %4 = "vector.extract"(%arg3) <{static_position = array<i64: 1>}> : (vector<2xf8E8M0FNU>) -> f8E8M0FNU
    %5 = "vector.insert"(%4, %1) <{static_position = array<i64: 0>}> : (f8E8M0FNU, vector<4xf8E8M0FNU>) -> vector<4xf8E8M0FNU>
    %6 = "amdgpu.scaled_mfma"(%arg0, %arg1, %0, %3, %5) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, scalesIdxA = 0 : i32, scalesIdxB = 0 : i32}> : (vector<32xf4E2M1FN>, vector<32xf4E2M1FN>, vector<4xf32>, vector<4xf8E8M0FNU>, vector<4xf8E8M0FNU>) -> vector<4xf32>
    "func.return"(%6) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept scaled_mfma_accept_2 {
            input: r#"func.func @scaled_mfma(%opA: vector<32xf4E2M1FN>, %opB: vector<32xf4E2M1FN>, %scalesA: vector<2x1x8x1xf8E8M0FNU>, %scalesB: vector<2x1x8x1xf8E8M0FNU>) -> (vector<4xf32>, vector<4xf32>) {
  %cst_0 = arith.constant dense<0.000000e+00> : vector<4xf32>
  %cst_1 = arith.constant dense<5.877470e-39> : vector<4xf8E8M0FNU>
  %scaleA = vector.extract %scalesA[0, 0, 3, 0] : f8E8M0FNU from vector<2x1x8x1xf8E8M0FNU>
  %sA = vector.insert %scaleA, %cst_1 [0] : f8E8M0FNU into vector<4xf8E8M0FNU>
  %scaleB = vector.extract %scalesB[0, 0, 6, 0] : f8E8M0FNU from vector<2x1x8x1xf8E8M0FNU>
  %sB = vector.insert %scaleB, %cst_1 [0] : f8E8M0FNU into vector<4xf8E8M0FNU>
  %res_0 = amdgpu.scaled_mfma 16x16x128 (%sA[0] * %opA) * (%sB[0] * %opB) + %cst_0 : vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, vector<4xf32>
  %scaleC = vector.extract %scalesA[1, 0, 1, 0] : f8E8M0FNU from vector<2x1x8x1xf8E8M0FNU>
  %sC = vector.insert %scaleC, %cst_1 [0] : f8E8M0FNU into vector<4xf8E8M0FNU>
  %scaleD = vector.extract %scalesB[1, 0, 4, 0] : f8E8M0FNU from vector<2x1x8x1xf8E8M0FNU>
  %sD = vector.insert %scaleD, %cst_1 [0] : f8E8M0FNU into vector<4xf8E8M0FNU>
  %res_1 = amdgpu.scaled_mfma 16x16x128 (%sC[0] * %opA) * (%sD[0] * %opB) + %cst_0 : vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, vector<4xf32>
  return %res_0, %res_1 : vector<4xf32>, vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @scaled_mfma(%arg0: vector<32xf4E2M1FN>, %arg1: vector<32xf4E2M1FN>, %arg2: vector<2x1x8x1xf8E8M0FNU>, %arg3: vector<2x1x8x1xf8E8M0FNU>) -> (vector<4xf32>, vector<4xf32>) {
    %cst = arith.constant dense<0.000000e+00> : vector<4xf32>
    %cst_0 = arith.constant dense<5.877470e-39> : vector<4xf8E8M0FNU>
    %0 = vector.extract %arg2[0, 0, 3, 0] : f8E8M0FNU from vector<2x1x8x1xf8E8M0FNU>
    %1 = vector.insert %0, %cst_0 [0] : f8E8M0FNU into vector<4xf8E8M0FNU>
    %2 = vector.extract %arg3[0, 0, 6, 0] : f8E8M0FNU from vector<2x1x8x1xf8E8M0FNU>
    %3 = vector.insert %2, %cst_0 [0] : f8E8M0FNU into vector<4xf8E8M0FNU>
    %4 = amdgpu.scaled_mfma 16x16x128 (%1[0] * %arg0) * (%3[0] * %arg1) + %cst : vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, vector<4xf32>
    %5 = vector.extract %arg2[1, 0, 1, 0] : f8E8M0FNU from vector<2x1x8x1xf8E8M0FNU>
    %6 = vector.insert %5, %cst_0 [0] : f8E8M0FNU into vector<4xf8E8M0FNU>
    %7 = vector.extract %arg3[1, 0, 4, 0] : f8E8M0FNU from vector<2x1x8x1xf8E8M0FNU>
    %8 = vector.insert %7, %cst_0 [0] : f8E8M0FNU into vector<4xf8E8M0FNU>
    %9 = amdgpu.scaled_mfma 16x16x128 (%6[0] * %arg0) * (%8[0] * %arg1) + %cst : vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, vector<4xf32>
    return %4, %9 : vector<4xf32>, vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<32xf4E2M1FN>, vector<32xf4E2M1FN>, vector<2x1x8x1xf8E8M0FNU>, vector<2x1x8x1xf8E8M0FNU>) -> (vector<4xf32>, vector<4xf32>), sym_name = "scaled_mfma"}> ({
  ^bb0(%arg0: vector<32xf4E2M1FN>, %arg1: vector<32xf4E2M1FN>, %arg2: vector<2x1x8x1xf8E8M0FNU>, %arg3: vector<2x1x8x1xf8E8M0FNU>):
    %0 = "arith.constant"() <{value = dense<0.000000e+00> : vector<4xf32>}> : () -> vector<4xf32>
    %1 = "arith.constant"() <{value = dense<5.877470e-39> : vector<4xf8E8M0FNU>}> : () -> vector<4xf8E8M0FNU>
    %2 = "vector.extract"(%arg2) <{static_position = array<i64: 0, 0, 3, 0>}> : (vector<2x1x8x1xf8E8M0FNU>) -> f8E8M0FNU
    %3 = "vector.insert"(%2, %1) <{static_position = array<i64: 0>}> : (f8E8M0FNU, vector<4xf8E8M0FNU>) -> vector<4xf8E8M0FNU>
    %4 = "vector.extract"(%arg3) <{static_position = array<i64: 0, 0, 6, 0>}> : (vector<2x1x8x1xf8E8M0FNU>) -> f8E8M0FNU
    %5 = "vector.insert"(%4, %1) <{static_position = array<i64: 0>}> : (f8E8M0FNU, vector<4xf8E8M0FNU>) -> vector<4xf8E8M0FNU>
    %6 = "amdgpu.scaled_mfma"(%arg0, %arg1, %0, %3, %5) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, scalesIdxA = 0 : i32, scalesIdxB = 0 : i32}> : (vector<32xf4E2M1FN>, vector<32xf4E2M1FN>, vector<4xf32>, vector<4xf8E8M0FNU>, vector<4xf8E8M0FNU>) -> vector<4xf32>
    %7 = "vector.extract"(%arg2) <{static_position = array<i64: 1, 0, 1, 0>}> : (vector<2x1x8x1xf8E8M0FNU>) -> f8E8M0FNU
    %8 = "vector.insert"(%7, %1) <{static_position = array<i64: 0>}> : (f8E8M0FNU, vector<4xf8E8M0FNU>) -> vector<4xf8E8M0FNU>
    %9 = "vector.extract"(%arg3) <{static_position = array<i64: 1, 0, 4, 0>}> : (vector<2x1x8x1xf8E8M0FNU>) -> f8E8M0FNU
    %10 = "vector.insert"(%9, %1) <{static_position = array<i64: 0>}> : (f8E8M0FNU, vector<4xf8E8M0FNU>) -> vector<4xf8E8M0FNU>
    %11 = "amdgpu.scaled_mfma"(%arg0, %arg1, %0, %8, %10) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, scalesIdxA = 0 : i32, scalesIdxB = 0 : i32}> : (vector<32xf4E2M1FN>, vector<32xf4E2M1FN>, vector<4xf32>, vector<4xf8E8M0FNU>, vector<4xf8E8M0FNU>) -> vector<4xf32>
    "func.return"(%6, %11) : (vector<4xf32>, vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
