#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.dot`: MLIR wrapper for AMDGPU v_dot* intrinsics
///
/// The `amdgpu.dot` op is an MLIR wrapper over the `v_dot*` family of intrinsics,
/// which compute `D = sum_i A[i] * B[i] + C`.
///
/// Variants (source, dest, signedness, chipset -> intrinsic).
///
/// ```text
/// | A elem   | B elem   | destC | signedness | chipset                   | ROCDL op                     |
/// |----------|----------|-------|------------|---------------------------|------------------------------|
/// | f16      | f16      | f32   | n/a        | gfx906+                   | fdot2                        |
/// | f16      | f16      | f16   | n/a        | gfx11+                    | fdot2.f16.f16                |
/// | bf16     | bf16     | f32   | n/a        | gfx11+, gfx950+           | fdot2.f32.bf16               |
/// | bf16     | bf16     | bf16  | n/a        | gfx11+                    | fdot2.bf16.bf16              |
/// | i16      | i16      | i32   | s / u      | gfx906+, no gfx11+/gfx12+ | sdot2 / udot2                |
/// | i8       | i8       | i32   | s / u      | gfx906+                   | sdot4 / udot4                |
/// | i8       | i8       | i32   | mixed      | gfx11+                    | sudot4                       |
/// | i4       | i4       | i32   | s / u      | gfx906+                   | sdot8 / udot8                |
/// | i4       | i4       | i32   | mixed      | gfx11+                    | sudot8                       |
/// | fp8/bf8  | fp8/bf8  | f32   | n/a        | gfx11.7, gfx12+           | dot4.f32.{fp8,bf8}.{fp8,bf8} |
/// ```
///
/// Example:
/// ```mlir
/// %r0 = amdgpu.dot %a * %b + %c : vector<4xi8>, vector<4xi8>, i32
/// %r1 = amdgpu.dot %a * %b + %c {unsignedA, unsignedB, clamp}
///     : vector<8xi4>, vector<8xi4>, i32
/// %r2 = amdgpu.dot %a * %b + %c {unsignedB}
///     : vector<4xi8>, vector<4xi8>, i32
/// %r3 = amdgpu.dot %a * %b + %c : vector<2xf16>, vector<2xf16>, f32
/// %r4 = amdgpu.dot %a * %b + %c : vector<2xf16>, vector<2xf16>, f16
/// %r5 = amdgpu.dot %a * %b + %c
///     : vector<4xf8E4M3FN>, vector<4xf8E5M2>, f32
/// ```
#[mlir::op(
    "amdgpu.dot",
    format = "$sourceA `*` $sourceB `+` $destC attr-dict `:` type($sourceA) `,` type($sourceB) `,` type($destC)",
    results(dest_d),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "unsignedA" = C::Unit,
        "unsignedB" = C::Unit,
        "clamp" = C::Unit
    ),
    types(
        "sourceA" = Tp::Or(&[
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::BF16),
                    Tp::Int(
                        Some(16),
                        Some(Sign::Signless)
                    )
                ])),
                Tp::NumElements(
                    Cmp::Eq,
                    2
                )
            ]),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(8),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F8E4M3FN),
                    Tp::Float(FloatKind::F8E5M2)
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
                Tp::Elem(&Tp::Int(
                    Some(4),
                    Some(Sign::Signless)
                )),
                Tp::NumElements(
                    Cmp::Eq,
                    8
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
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::BF16),
                    Tp::Int(
                        Some(16),
                        Some(Sign::Signless)
                    )
                ])),
                Tp::NumElements(
                    Cmp::Eq,
                    2
                )
            ]),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(8),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F8E4M3FN),
                    Tp::Float(FloatKind::F8E5M2)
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
                Tp::Elem(&Tp::Int(
                    Some(4),
                    Some(Sign::Signless)
                )),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                )
            ])
        ]),
        "destC" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::BF16),
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )
        ]),
        "destD" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::BF16),
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )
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
pub struct DotOp<'a> {
    #[slot(source_a_ty, name = "sourceA")]
    pub source_a: ValueId,
    #[slot(source_b_ty, name = "sourceB")]
    pub source_b: ValueId,
    #[slot(dest_d, name = "destC")]
    pub dest_c: ValueId,
    #[attr(name = "unsignedA")]
    pub unsigned_a: bool,
    #[attr(name = "unsignedB")]
    pub unsigned_b: bool,
    pub clamp: bool,
    pub source_a_ty: Type<'a>,
    pub source_b_ty: Type<'a>,
    pub dest_d: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept dot_accept_0 {
            input: r#"func.func @dot_fp8_fp8(%a: vector<4xf8E4M3FN>, %b: vector<4xf8E4M3FN>, %c: f32) -> f32 {
  %r = amdgpu.dot %a * %b + %c : vector<4xf8E4M3FN>, vector<4xf8E4M3FN>, f32
  func.return %r : f32
}

func.func @dot_fp8_bf8(%a: vector<4xf8E4M3FN>, %b: vector<4xf8E5M2>, %c: f32) -> f32 {
  %r = amdgpu.dot %a * %b + %c : vector<4xf8E4M3FN>, vector<4xf8E5M2>, f32
  func.return %r : f32
}

func.func @dot_bf8_fp8(%a: vector<4xf8E5M2>, %b: vector<4xf8E4M3FN>, %c: f32) -> f32 {
  %r = amdgpu.dot %a * %b + %c : vector<4xf8E5M2>, vector<4xf8E4M3FN>, f32
  func.return %r : f32
}

func.func @dot_bf8_bf8(%a: vector<4xf8E5M2>, %b: vector<4xf8E5M2>, %c: f32) -> f32 {
  %r = amdgpu.dot %a * %b + %c : vector<4xf8E5M2>, vector<4xf8E5M2>, f32
  func.return %r : f32
}
"#,
            custom: r#"module {
  func.func @dot_fp8_fp8(%arg0: vector<4xf8E4M3FN>, %arg1: vector<4xf8E4M3FN>, %arg2: f32) -> f32 {
    %0 = amdgpu.dot %arg0 * %arg1 + %arg2 : vector<4xf8E4M3FN>, vector<4xf8E4M3FN>, f32
    return %0 : f32
  }
  func.func @dot_fp8_bf8(%arg0: vector<4xf8E4M3FN>, %arg1: vector<4xf8E5M2>, %arg2: f32) -> f32 {
    %0 = amdgpu.dot %arg0 * %arg1 + %arg2 : vector<4xf8E4M3FN>, vector<4xf8E5M2>, f32
    return %0 : f32
  }
  func.func @dot_bf8_fp8(%arg0: vector<4xf8E5M2>, %arg1: vector<4xf8E4M3FN>, %arg2: f32) -> f32 {
    %0 = amdgpu.dot %arg0 * %arg1 + %arg2 : vector<4xf8E5M2>, vector<4xf8E4M3FN>, f32
    return %0 : f32
  }
  func.func @dot_bf8_bf8(%arg0: vector<4xf8E5M2>, %arg1: vector<4xf8E5M2>, %arg2: f32) -> f32 {
    %0 = amdgpu.dot %arg0 * %arg1 + %arg2 : vector<4xf8E5M2>, vector<4xf8E5M2>, f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf8E4M3FN>, vector<4xf8E4M3FN>, f32) -> f32, sym_name = "dot_fp8_fp8"}> ({
  ^bb0(%arg9: vector<4xf8E4M3FN>, %arg10: vector<4xf8E4M3FN>, %arg11: f32):
    %3 = "amdgpu.dot"(%arg9, %arg10, %arg11) : (vector<4xf8E4M3FN>, vector<4xf8E4M3FN>, f32) -> f32
    "func.return"(%3) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf8E4M3FN>, vector<4xf8E5M2>, f32) -> f32, sym_name = "dot_fp8_bf8"}> ({
  ^bb0(%arg6: vector<4xf8E4M3FN>, %arg7: vector<4xf8E5M2>, %arg8: f32):
    %2 = "amdgpu.dot"(%arg6, %arg7, %arg8) : (vector<4xf8E4M3FN>, vector<4xf8E5M2>, f32) -> f32
    "func.return"(%2) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf8E5M2>, vector<4xf8E4M3FN>, f32) -> f32, sym_name = "dot_bf8_fp8"}> ({
  ^bb0(%arg3: vector<4xf8E5M2>, %arg4: vector<4xf8E4M3FN>, %arg5: f32):
    %1 = "amdgpu.dot"(%arg3, %arg4, %arg5) : (vector<4xf8E5M2>, vector<4xf8E4M3FN>, f32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf8E5M2>, vector<4xf8E5M2>, f32) -> f32, sym_name = "dot_bf8_bf8"}> ({
  ^bb0(%arg0: vector<4xf8E5M2>, %arg1: vector<4xf8E5M2>, %arg2: f32):
    %0 = "amdgpu.dot"(%arg0, %arg1, %arg2) : (vector<4xf8E5M2>, vector<4xf8E5M2>, f32) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dot_accept_1 {
            input: r#"func.func @dot_fdot2_f16_f16(%a: vector<2xf16>, %b: vector<2xf16>, %c: f16) -> f16 {
  %r = amdgpu.dot %a * %b + %c : vector<2xf16>, vector<2xf16>, f16
  func.return %r : f16
}

func.func @dot_fdot2_bf16_bf16(%a: vector<2xbf16>, %b: vector<2xbf16>, %c: bf16) -> bf16 {
  %r = amdgpu.dot %a * %b + %c : vector<2xbf16>, vector<2xbf16>, bf16
  func.return %r : bf16
}

func.func @dot_fdot2_f32_bf16(%a: vector<2xbf16>, %b: vector<2xbf16>, %c: f32) -> f32 {
  %r = amdgpu.dot %a * %b + %c : vector<2xbf16>, vector<2xbf16>, f32
  func.return %r : f32
}

func.func @dot_sdot4_gfx11_uniform_sign(%a: vector<4xi8>, %b: vector<4xi8>, %c: i32) -> i32 {
  %r = amdgpu.dot %a * %b + %c : vector<4xi8>, vector<4xi8>, i32
  func.return %r : i32
}

func.func @dot_sudot4_signA_unsignedB(%a: vector<4xi8>, %b: vector<4xi8>, %c: i32) -> i32 {
  %r = amdgpu.dot %a * %b + %c {unsignedB} : vector<4xi8>, vector<4xi8>, i32
  func.return %r : i32
}

func.func @dot_sudot4_unsignedA_signB_clamp(%a: vector<4xi8>, %b: vector<4xi8>, %c: i32) -> i32 {
  %r = amdgpu.dot %a * %b + %c {unsignedA, clamp} : vector<4xi8>, vector<4xi8>, i32
  func.return %r : i32
}

func.func @dot_sudot8(%a: vector<8xi4>, %b: vector<8xi4>, %c: i32) -> i32 {
  %r = amdgpu.dot %a * %b + %c {unsignedB} : vector<8xi4>, vector<8xi4>, i32
  func.return %r : i32
}
"#,
            custom: r#"module {
  func.func @dot_fdot2_f16_f16(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: f16) -> f16 {
    %0 = amdgpu.dot %arg0 * %arg1 + %arg2 : vector<2xf16>, vector<2xf16>, f16
    return %0 : f16
  }
  func.func @dot_fdot2_bf16_bf16(%arg0: vector<2xbf16>, %arg1: vector<2xbf16>, %arg2: bf16) -> bf16 {
    %0 = amdgpu.dot %arg0 * %arg1 + %arg2 : vector<2xbf16>, vector<2xbf16>, bf16
    return %0 : bf16
  }
  func.func @dot_fdot2_f32_bf16(%arg0: vector<2xbf16>, %arg1: vector<2xbf16>, %arg2: f32) -> f32 {
    %0 = amdgpu.dot %arg0 * %arg1 + %arg2 : vector<2xbf16>, vector<2xbf16>, f32
    return %0 : f32
  }
  func.func @dot_sdot4_gfx11_uniform_sign(%arg0: vector<4xi8>, %arg1: vector<4xi8>, %arg2: i32) -> i32 {
    %0 = amdgpu.dot %arg0 * %arg1 + %arg2 : vector<4xi8>, vector<4xi8>, i32
    return %0 : i32
  }
  func.func @dot_sudot4_signA_unsignedB(%arg0: vector<4xi8>, %arg1: vector<4xi8>, %arg2: i32) -> i32 {
    %0 = amdgpu.dot %arg0 * %arg1 + %arg2 {unsignedB} : vector<4xi8>, vector<4xi8>, i32
    return %0 : i32
  }
  func.func @dot_sudot4_unsignedA_signB_clamp(%arg0: vector<4xi8>, %arg1: vector<4xi8>, %arg2: i32) -> i32 {
    %0 = amdgpu.dot %arg0 * %arg1 + %arg2 {clamp, unsignedA} : vector<4xi8>, vector<4xi8>, i32
    return %0 : i32
  }
  func.func @dot_sudot8(%arg0: vector<8xi4>, %arg1: vector<8xi4>, %arg2: i32) -> i32 {
    %0 = amdgpu.dot %arg0 * %arg1 + %arg2 {unsignedB} : vector<8xi4>, vector<8xi4>, i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf16>, vector<2xf16>, f16) -> f16, sym_name = "dot_fdot2_f16_f16"}> ({
  ^bb0(%arg18: vector<2xf16>, %arg19: vector<2xf16>, %arg20: f16):
    %6 = "amdgpu.dot"(%arg18, %arg19, %arg20) : (vector<2xf16>, vector<2xf16>, f16) -> f16
    "func.return"(%6) : (f16) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xbf16>, vector<2xbf16>, bf16) -> bf16, sym_name = "dot_fdot2_bf16_bf16"}> ({
  ^bb0(%arg15: vector<2xbf16>, %arg16: vector<2xbf16>, %arg17: bf16):
    %5 = "amdgpu.dot"(%arg15, %arg16, %arg17) : (vector<2xbf16>, vector<2xbf16>, bf16) -> bf16
    "func.return"(%5) : (bf16) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xbf16>, vector<2xbf16>, f32) -> f32, sym_name = "dot_fdot2_f32_bf16"}> ({
  ^bb0(%arg12: vector<2xbf16>, %arg13: vector<2xbf16>, %arg14: f32):
    %4 = "amdgpu.dot"(%arg12, %arg13, %arg14) : (vector<2xbf16>, vector<2xbf16>, f32) -> f32
    "func.return"(%4) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi8>, vector<4xi8>, i32) -> i32, sym_name = "dot_sdot4_gfx11_uniform_sign"}> ({
  ^bb0(%arg9: vector<4xi8>, %arg10: vector<4xi8>, %arg11: i32):
    %3 = "amdgpu.dot"(%arg9, %arg10, %arg11) : (vector<4xi8>, vector<4xi8>, i32) -> i32
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi8>, vector<4xi8>, i32) -> i32, sym_name = "dot_sudot4_signA_unsignedB"}> ({
  ^bb0(%arg6: vector<4xi8>, %arg7: vector<4xi8>, %arg8: i32):
    %2 = "amdgpu.dot"(%arg6, %arg7, %arg8) <{unsignedB}> : (vector<4xi8>, vector<4xi8>, i32) -> i32
    "func.return"(%2) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi8>, vector<4xi8>, i32) -> i32, sym_name = "dot_sudot4_unsignedA_signB_clamp"}> ({
  ^bb0(%arg3: vector<4xi8>, %arg4: vector<4xi8>, %arg5: i32):
    %1 = "amdgpu.dot"(%arg3, %arg4, %arg5) <{clamp, unsignedA}> : (vector<4xi8>, vector<4xi8>, i32) -> i32
    "func.return"(%1) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<8xi4>, vector<8xi4>, i32) -> i32, sym_name = "dot_sudot8"}> ({
  ^bb0(%arg0: vector<8xi4>, %arg1: vector<8xi4>, %arg2: i32):
    %0 = "amdgpu.dot"(%arg0, %arg1, %arg2) <{unsignedB}> : (vector<8xi4>, vector<8xi4>, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dot_accept_2 {
            input: r#"func.func @dot_fdot2(%a: vector<2xf16>, %b: vector<2xf16>, %c: f32) -> f32 {
  %r = amdgpu.dot %a * %b + %c : vector<2xf16>, vector<2xf16>, f32
  func.return %r : f32
}

func.func @dot_fdot2_clamp(%a: vector<2xf16>, %b: vector<2xf16>, %c: f32) -> f32 {
  %r = amdgpu.dot %a * %b + %c {clamp} : vector<2xf16>, vector<2xf16>, f32
  func.return %r : f32
}

func.func @dot_sdot2(%a: vector<2xi16>, %b: vector<2xi16>, %c: i32) -> i32 {
  %r = amdgpu.dot %a * %b + %c : vector<2xi16>, vector<2xi16>, i32
  func.return %r : i32
}

func.func @dot_udot2_clamp(%a: vector<2xi16>, %b: vector<2xi16>, %c: i32) -> i32 {
  %r = amdgpu.dot %a * %b + %c {unsignedA, unsignedB, clamp} : vector<2xi16>, vector<2xi16>, i32
  func.return %r : i32
}

func.func @dot_sdot4(%a: vector<4xi8>, %b: vector<4xi8>, %c: i32) -> i32 {
  %r = amdgpu.dot %a * %b + %c : vector<4xi8>, vector<4xi8>, i32
  func.return %r : i32
}

func.func @dot_udot4_clamp(%a: vector<4xi8>, %b: vector<4xi8>, %c: i32) -> i32 {
  %r = amdgpu.dot %a * %b + %c {unsignedA, unsignedB, clamp} : vector<4xi8>, vector<4xi8>, i32
  func.return %r : i32
}

func.func @dot_sdot8(%a: vector<8xi4>, %b: vector<8xi4>, %c: i32) -> i32 {
  %r = amdgpu.dot %a * %b + %c : vector<8xi4>, vector<8xi4>, i32
  func.return %r : i32
}

func.func @dot_udot8(%a: vector<8xi4>, %b: vector<8xi4>, %c: i32) -> i32 {
  %r = amdgpu.dot %a * %b + %c {unsignedA, unsignedB} : vector<8xi4>, vector<8xi4>, i32
  func.return %r : i32
}
"#,
            custom: r#"module {
  func.func @dot_fdot2(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: f32) -> f32 {
    %0 = amdgpu.dot %arg0 * %arg1 + %arg2 : vector<2xf16>, vector<2xf16>, f32
    return %0 : f32
  }
  func.func @dot_fdot2_clamp(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: f32) -> f32 {
    %0 = amdgpu.dot %arg0 * %arg1 + %arg2 {clamp} : vector<2xf16>, vector<2xf16>, f32
    return %0 : f32
  }
  func.func @dot_sdot2(%arg0: vector<2xi16>, %arg1: vector<2xi16>, %arg2: i32) -> i32 {
    %0 = amdgpu.dot %arg0 * %arg1 + %arg2 : vector<2xi16>, vector<2xi16>, i32
    return %0 : i32
  }
  func.func @dot_udot2_clamp(%arg0: vector<2xi16>, %arg1: vector<2xi16>, %arg2: i32) -> i32 {
    %0 = amdgpu.dot %arg0 * %arg1 + %arg2 {clamp, unsignedA, unsignedB} : vector<2xi16>, vector<2xi16>, i32
    return %0 : i32
  }
  func.func @dot_sdot4(%arg0: vector<4xi8>, %arg1: vector<4xi8>, %arg2: i32) -> i32 {
    %0 = amdgpu.dot %arg0 * %arg1 + %arg2 : vector<4xi8>, vector<4xi8>, i32
    return %0 : i32
  }
  func.func @dot_udot4_clamp(%arg0: vector<4xi8>, %arg1: vector<4xi8>, %arg2: i32) -> i32 {
    %0 = amdgpu.dot %arg0 * %arg1 + %arg2 {clamp, unsignedA, unsignedB} : vector<4xi8>, vector<4xi8>, i32
    return %0 : i32
  }
  func.func @dot_sdot8(%arg0: vector<8xi4>, %arg1: vector<8xi4>, %arg2: i32) -> i32 {
    %0 = amdgpu.dot %arg0 * %arg1 + %arg2 : vector<8xi4>, vector<8xi4>, i32
    return %0 : i32
  }
  func.func @dot_udot8(%arg0: vector<8xi4>, %arg1: vector<8xi4>, %arg2: i32) -> i32 {
    %0 = amdgpu.dot %arg0 * %arg1 + %arg2 {unsignedA, unsignedB} : vector<8xi4>, vector<8xi4>, i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf16>, vector<2xf16>, f32) -> f32, sym_name = "dot_fdot2"}> ({
  ^bb0(%arg21: vector<2xf16>, %arg22: vector<2xf16>, %arg23: f32):
    %7 = "amdgpu.dot"(%arg21, %arg22, %arg23) : (vector<2xf16>, vector<2xf16>, f32) -> f32
    "func.return"(%7) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf16>, vector<2xf16>, f32) -> f32, sym_name = "dot_fdot2_clamp"}> ({
  ^bb0(%arg18: vector<2xf16>, %arg19: vector<2xf16>, %arg20: f32):
    %6 = "amdgpu.dot"(%arg18, %arg19, %arg20) <{clamp}> : (vector<2xf16>, vector<2xf16>, f32) -> f32
    "func.return"(%6) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xi16>, vector<2xi16>, i32) -> i32, sym_name = "dot_sdot2"}> ({
  ^bb0(%arg15: vector<2xi16>, %arg16: vector<2xi16>, %arg17: i32):
    %5 = "amdgpu.dot"(%arg15, %arg16, %arg17) : (vector<2xi16>, vector<2xi16>, i32) -> i32
    "func.return"(%5) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xi16>, vector<2xi16>, i32) -> i32, sym_name = "dot_udot2_clamp"}> ({
  ^bb0(%arg12: vector<2xi16>, %arg13: vector<2xi16>, %arg14: i32):
    %4 = "amdgpu.dot"(%arg12, %arg13, %arg14) <{clamp, unsignedA, unsignedB}> : (vector<2xi16>, vector<2xi16>, i32) -> i32
    "func.return"(%4) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi8>, vector<4xi8>, i32) -> i32, sym_name = "dot_sdot4"}> ({
  ^bb0(%arg9: vector<4xi8>, %arg10: vector<4xi8>, %arg11: i32):
    %3 = "amdgpu.dot"(%arg9, %arg10, %arg11) : (vector<4xi8>, vector<4xi8>, i32) -> i32
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi8>, vector<4xi8>, i32) -> i32, sym_name = "dot_udot4_clamp"}> ({
  ^bb0(%arg6: vector<4xi8>, %arg7: vector<4xi8>, %arg8: i32):
    %2 = "amdgpu.dot"(%arg6, %arg7, %arg8) <{clamp, unsignedA, unsignedB}> : (vector<4xi8>, vector<4xi8>, i32) -> i32
    "func.return"(%2) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<8xi4>, vector<8xi4>, i32) -> i32, sym_name = "dot_sdot8"}> ({
  ^bb0(%arg3: vector<8xi4>, %arg4: vector<8xi4>, %arg5: i32):
    %1 = "amdgpu.dot"(%arg3, %arg4, %arg5) : (vector<8xi4>, vector<8xi4>, i32) -> i32
    "func.return"(%1) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<8xi4>, vector<8xi4>, i32) -> i32, sym_name = "dot_udot8"}> ({
  ^bb0(%arg0: vector<8xi4>, %arg1: vector<8xi4>, %arg2: i32):
    %0 = "amdgpu.dot"(%arg0, %arg1, %arg2) <{unsignedA, unsignedB}> : (vector<8xi4>, vector<8xi4>, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
