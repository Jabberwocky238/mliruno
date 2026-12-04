#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.wmma`: MLIR wrapper for wmma instructions
///
/// The `amdgpu.wmma` op is an MLIR wrapper around intrinsics for various `wmma`
/// instructions in the AMDGPU architecture, which perform matrix multiplication.
///
/// On gfx11/RDNA3, wmma intrinsics have M=N=K=16 dimensions.
///
/// On gfx12/RDNA4, wmma intrinsics have M=N=16 dimensions and support K=16 for
/// all element types, and K=32 for i4 sources.
///
/// On gfx1250, wmma intrinsics have M=N=16 and K dimensions of 4, 32, 64, or 128,
/// depending on the element types.
///
/// On gfx11/RDNA3, emitting f16->f16 (or bf16->bf16) wmma the output is a 16xf16
/// (or 16xbf16) vector containing only 8 valid values:
///   - If `subwordOffset` is 0, then the output is stored at indices 0, 2, 4, ..., 14.
///   - If `subwordOffset` is 1, then the output is stored at indices 1, 3, 5, ..., 15.
/// On gfx12/RDNA4 and gfx1250, the result is instead returned as vector where all
/// the values are valid and the `subwordOffset` must be `0`, as it cannot be used.
///
/// `unsignedA` and `unsignedB` flag that the `int8` LLVM inputs are unsigned.
///
/// The `clamp` flag is used to saturate the output of type T to `numeric_limits<T>::max()`
/// in case of overflow.
///
/// The `wave64`attribute indicates whether an op is designed for 64 threads wavefont.
///
/// Example:
/// ```mlir
///   %0 = amdgpu.wmma 16x16x16 %matA * %matB + %matC : vector<8xf16>, vector<8xf16>, vector<8xf16>
///
///   %1 = amdgpu.wmma 16x16x64 %matD * %matE + %matF : vector<32xi8>, vector<8xf32>, vector<8xf32>
///
///   %2 = amdgpu.wmma 16x16x128 %matG * %matH + %matI : vector<64xf4E2M1FN>, vector<64xf4E2M1FN>, vector<8xf32>
///
///   %3 = amdgpu.wmma 16x16x4 %matJ * %matK + %matL : vector<2xf32>, vector<2xf32>, vector<8xf32>
/// ```
#[mlir::op(
    "amdgpu.wmma",
    format = "custom<MNKDimensionList>($m, $n, $k) $sourceA `*` $sourceB `+` $destC attr-dict `:` type($sourceA) `,` type($sourceB) `,` type($destC)",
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
                Tp::Elem(&Tp::Float(FloatKind::F32)),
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
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::BF16)
                ])),
                Tp::Or(&[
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
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(8),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(8),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(8),
                        Some(Sign::Unsigned)
                    )
                ])),
                Tp::Or(&[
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
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        32
                    )
                ])
            ]),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F8E4M3FN),
                    Tp::Float(FloatKind::F8E5M2)
                ])),
                Tp::Or(&[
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
                        32
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        64
                    )
                ])
            ]),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(4),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(4),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(4),
                        Some(Sign::Unsigned)
                    )
                ])),
                Tp::Or(&[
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
        "sourceB" = Tp::Or(&[
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Float(FloatKind::F32)),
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
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::BF16)
                ])),
                Tp::Or(&[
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
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(8),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(8),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(8),
                        Some(Sign::Unsigned)
                    )
                ])),
                Tp::Or(&[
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
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        32
                    )
                ])
            ]),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F8E4M3FN),
                    Tp::Float(FloatKind::F8E5M2)
                ])),
                Tp::Or(&[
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
                        32
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        64
                    )
                ])
            ]),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(4),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(4),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(4),
                        Some(Sign::Unsigned)
                    )
                ])),
                Tp::Or(&[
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
        "destC" = Tp::Or(&[
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F32),
                    Tp::Int(
                        Some(32),
                        Some(Sign::Signless)
                    )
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
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::BF16)
                ])),
                Tp::Or(&[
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
        "destD" = Tp::Or(&[
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F32),
                    Tp::Int(
                        Some(32),
                        Some(Sign::Signless)
                    )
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
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::BF16)
                ])),
                Tp::Or(&[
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
pub struct WMMAOp<'a> {
    #[slot(source_a_ty, name = "sourceA")]
    pub source_a: ValueId,
    #[slot(source_b_ty, name = "sourceB")]
    pub source_b: ValueId,
    #[slot(dest_d, name = "destC")]
    pub dest_c: ValueId,
    #[attr(int = "i32")]
    pub m: Attribute<'a>,
    #[attr(int = "i32")]
    pub n: Attribute<'a>,
    #[attr(int = "i32")]
    pub k: Attribute<'a>,
    #[attr(name = "subwordOffset", int = "i32", default = "0")]
    pub subword_offset: Option<Attribute<'a>>,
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
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept wmma_doc {
            input: r#"func.func @f(%matA: vector<8xf16>, %matB: vector<8xf16>, %matC: vector<8xf16>) {
    %0 = amdgpu.wmma 16x16x16 %matA * %matB + %matC : vector<8xf16>, vector<8xf16>, vector<8xf16>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: vector<8xf16>, %arg1: vector<8xf16>, %arg2: vector<8xf16>) {
    %0 = amdgpu.wmma 16x16x16 %arg0 * %arg1 + %arg2 : vector<8xf16>, vector<8xf16>, vector<8xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xf16>, vector<8xf16>, vector<8xf16>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<8xf16>, %arg1: vector<8xf16>, %arg2: vector<8xf16>):
    %0 = "amdgpu.wmma"(%arg0, %arg1, %arg2) <{k = 16 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<8xf16>, vector<8xf16>, vector<8xf16>) -> vector<8xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wmma_cover_0 {
            input: r#"func.func @wmma_k64(%arg0 : vector<32xi8>, %arg1 : vector<32xf8E4M3FN>, %arg2 : vector<32xf8E5M2>,
                    %arg3 : vector<8xi32>, %arg4 : vector<8xf32>, %arg5 : vector<8xf16>) {
  amdgpu.wmma 16x16x64 %arg0 * %arg0 + %arg3 {clamp} : vector<32xi8>, vector<32xi8>, vector<8xi32>

  amdgpu.wmma 16x16x64 %arg1 * %arg1 + %arg4 : vector<32xf8E4M3FN>, vector<32xf8E4M3FN>, vector<8xf32>

  amdgpu.wmma 16x16x64 %arg1 * %arg1 + %arg5 : vector<32xf8E4M3FN>, vector<32xf8E4M3FN>, vector<8xf16>

  amdgpu.wmma 16x16x64 %arg1 * %arg2 + %arg4 : vector<32xf8E4M3FN>, vector<32xf8E5M2>, vector<8xf32>

  amdgpu.wmma 16x16x64 %arg1 * %arg2 + %arg5 : vector<32xf8E4M3FN>, vector<32xf8E5M2>, vector<8xf16>

  amdgpu.wmma 16x16x64 %arg2 * %arg2 + %arg4 : vector<32xf8E5M2>, vector<32xf8E5M2>, vector<8xf32>

  amdgpu.wmma 16x16x64 %arg2 * %arg2 + %arg5 : vector<32xf8E5M2>, vector<32xf8E5M2>, vector<8xf16>

  amdgpu.wmma 16x16x64 %arg2 * %arg1 + %arg4 : vector<32xf8E5M2>, vector<32xf8E4M3FN>, vector<8xf32>

  amdgpu.wmma 16x16x64 %arg2 * %arg1 + %arg5 : vector<32xf8E5M2>, vector<32xf8E4M3FN>, vector<8xf16>

  return
}
"#,
            custom: r#"module {
  func.func @wmma_k64(%arg0: vector<32xi8>, %arg1: vector<32xf8E4M3FN>, %arg2: vector<32xf8E5M2>, %arg3: vector<8xi32>, %arg4: vector<8xf32>, %arg5: vector<8xf16>) {
    %0 = amdgpu.wmma 16x16x64 %arg0 * %arg0 + %arg3 {clamp} : vector<32xi8>, vector<32xi8>, vector<8xi32>
    %1 = amdgpu.wmma 16x16x64 %arg1 * %arg1 + %arg4 : vector<32xf8E4M3FN>, vector<32xf8E4M3FN>, vector<8xf32>
    %2 = amdgpu.wmma 16x16x64 %arg1 * %arg1 + %arg5 : vector<32xf8E4M3FN>, vector<32xf8E4M3FN>, vector<8xf16>
    %3 = amdgpu.wmma 16x16x64 %arg1 * %arg2 + %arg4 : vector<32xf8E4M3FN>, vector<32xf8E5M2>, vector<8xf32>
    %4 = amdgpu.wmma 16x16x64 %arg1 * %arg2 + %arg5 : vector<32xf8E4M3FN>, vector<32xf8E5M2>, vector<8xf16>
    %5 = amdgpu.wmma 16x16x64 %arg2 * %arg2 + %arg4 : vector<32xf8E5M2>, vector<32xf8E5M2>, vector<8xf32>
    %6 = amdgpu.wmma 16x16x64 %arg2 * %arg2 + %arg5 : vector<32xf8E5M2>, vector<32xf8E5M2>, vector<8xf16>
    %7 = amdgpu.wmma 16x16x64 %arg2 * %arg1 + %arg4 : vector<32xf8E5M2>, vector<32xf8E4M3FN>, vector<8xf32>
    %8 = amdgpu.wmma 16x16x64 %arg2 * %arg1 + %arg5 : vector<32xf8E5M2>, vector<32xf8E4M3FN>, vector<8xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<32xi8>, vector<32xf8E4M3FN>, vector<32xf8E5M2>, vector<8xi32>, vector<8xf32>, vector<8xf16>) -> (), sym_name = "wmma_k64"}> ({
  ^bb0(%arg0: vector<32xi8>, %arg1: vector<32xf8E4M3FN>, %arg2: vector<32xf8E5M2>, %arg3: vector<8xi32>, %arg4: vector<8xf32>, %arg5: vector<8xf16>):
    %0 = "amdgpu.wmma"(%arg0, %arg0, %arg3) <{clamp, k = 64 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<32xi8>, vector<32xi8>, vector<8xi32>) -> vector<8xi32>
    %1 = "amdgpu.wmma"(%arg1, %arg1, %arg4) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<32xf8E4M3FN>, vector<32xf8E4M3FN>, vector<8xf32>) -> vector<8xf32>
    %2 = "amdgpu.wmma"(%arg1, %arg1, %arg5) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<32xf8E4M3FN>, vector<32xf8E4M3FN>, vector<8xf16>) -> vector<8xf16>
    %3 = "amdgpu.wmma"(%arg1, %arg2, %arg4) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<32xf8E4M3FN>, vector<32xf8E5M2>, vector<8xf32>) -> vector<8xf32>
    %4 = "amdgpu.wmma"(%arg1, %arg2, %arg5) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<32xf8E4M3FN>, vector<32xf8E5M2>, vector<8xf16>) -> vector<8xf16>
    %5 = "amdgpu.wmma"(%arg2, %arg2, %arg4) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<32xf8E5M2>, vector<32xf8E5M2>, vector<8xf32>) -> vector<8xf32>
    %6 = "amdgpu.wmma"(%arg2, %arg2, %arg5) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<32xf8E5M2>, vector<32xf8E5M2>, vector<8xf16>) -> vector<8xf16>
    %7 = "amdgpu.wmma"(%arg2, %arg1, %arg4) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<32xf8E5M2>, vector<32xf8E4M3FN>, vector<8xf32>) -> vector<8xf32>
    %8 = "amdgpu.wmma"(%arg2, %arg1, %arg5) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<32xf8E5M2>, vector<32xf8E4M3FN>, vector<8xf16>) -> vector<8xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wmma_cover_1 {
            input: r#"func.func @wmma_to_rocdl(%arg0 : vector<16xf16>, %arg1 : vector<8xf32>, %arg2 : vector<4xf32>,
                         %arg3 : vector<16xbf16>, %arg4 : vector<8xf16>, %arg5 : vector<8xbf16>,
                         %arg6 : vector<16xi8>, %arg7 : vector<8xi32>, %arg8 : vector<4xi32>,
                         %arg9 : vector<16xui8>, %arg10 : vector<16xi4>, %arg11 : vector<8xi4>) {
  amdgpu.wmma 16x16x16 %arg0 * %arg0 + %arg1 {subwordOffset = 0 : i32} : vector<16xf16>, vector<16xf16>, vector<8xf32>
  amdgpu.wmma 16x16x16 %arg0 * %arg0 + %arg2 {subwordOffset = 0 : i32} : vector<16xf16>, vector<16xf16>, vector<4xf32>
  amdgpu.wmma 16x16x16 %arg3 * %arg3 + %arg1 {subwordOffset = 0 : i32} : vector<16xbf16>, vector<16xbf16>, vector<8xf32>
  amdgpu.wmma 16x16x16 %arg3 * %arg3 + %arg2 {subwordOffset = 0 : i32} : vector<16xbf16>, vector<16xbf16>, vector<4xf32>
  amdgpu.wmma 16x16x16 %arg0 * %arg0 + %arg0 {subwordOffset = 1 : i32}: vector<16xf16>, vector<16xf16>, vector<16xf16>
  amdgpu.wmma 16x16x16 %arg0 * %arg0 + %arg4 {subwordOffset = 0 : i32}: vector<16xf16>, vector<16xf16>, vector<8xf16>
  amdgpu.wmma 16x16x16 %arg3 * %arg3 + %arg3 {subwordOffset = 1 : i32}: vector<16xbf16>, vector<16xbf16>, vector<16xbf16>
  amdgpu.wmma 16x16x16 %arg3 * %arg3 + %arg5 {subwordOffset = 0 : i32}: vector<16xbf16>, vector<16xbf16>, vector<8xbf16>
  amdgpu.wmma 16x16x16 %arg6 * %arg6 + %arg7 {clamp}: vector<16xi8>, vector<16xi8>, vector<8xi32>
  amdgpu.wmma 16x16x16 %arg9 * %arg9 + %arg8 {unsignedA, unsignedB, clamp}: vector<16xui8>, vector<16xui8>, vector<4xi32>
  amdgpu.wmma 16x16x16 %arg10 * %arg10 + %arg7 {clamp}: vector<16xi4>, vector<16xi4>, vector<8xi32>
  amdgpu.wmma 16x16x16 %arg11 * %arg11 + %arg8 {clamp}: vector<8xi4>, vector<8xi4>, vector<4xi32>

  return
}
"#,
            custom: r#"module {
  func.func @wmma_to_rocdl(%arg0: vector<16xf16>, %arg1: vector<8xf32>, %arg2: vector<4xf32>, %arg3: vector<16xbf16>, %arg4: vector<8xf16>, %arg5: vector<8xbf16>, %arg6: vector<16xi8>, %arg7: vector<8xi32>, %arg8: vector<4xi32>, %arg9: vector<16xui8>, %arg10: vector<16xi4>, %arg11: vector<8xi4>) {
    %0 = amdgpu.wmma 16x16x16 %arg0 * %arg0 + %arg1 : vector<16xf16>, vector<16xf16>, vector<8xf32>
    %1 = amdgpu.wmma 16x16x16 %arg0 * %arg0 + %arg2 : vector<16xf16>, vector<16xf16>, vector<4xf32>
    %2 = amdgpu.wmma 16x16x16 %arg3 * %arg3 + %arg1 : vector<16xbf16>, vector<16xbf16>, vector<8xf32>
    %3 = amdgpu.wmma 16x16x16 %arg3 * %arg3 + %arg2 : vector<16xbf16>, vector<16xbf16>, vector<4xf32>
    %4 = amdgpu.wmma 16x16x16 %arg0 * %arg0 + %arg0 {subwordOffset = 1 : i32} : vector<16xf16>, vector<16xf16>, vector<16xf16>
    %5 = amdgpu.wmma 16x16x16 %arg0 * %arg0 + %arg4 : vector<16xf16>, vector<16xf16>, vector<8xf16>
    %6 = amdgpu.wmma 16x16x16 %arg3 * %arg3 + %arg3 {subwordOffset = 1 : i32} : vector<16xbf16>, vector<16xbf16>, vector<16xbf16>
    %7 = amdgpu.wmma 16x16x16 %arg3 * %arg3 + %arg5 : vector<16xbf16>, vector<16xbf16>, vector<8xbf16>
    %8 = amdgpu.wmma 16x16x16 %arg6 * %arg6 + %arg7 {clamp} : vector<16xi8>, vector<16xi8>, vector<8xi32>
    %9 = amdgpu.wmma 16x16x16 %arg9 * %arg9 + %arg8 {clamp, unsignedA, unsignedB} : vector<16xui8>, vector<16xui8>, vector<4xi32>
    %10 = amdgpu.wmma 16x16x16 %arg10 * %arg10 + %arg7 {clamp} : vector<16xi4>, vector<16xi4>, vector<8xi32>
    %11 = amdgpu.wmma 16x16x16 %arg11 * %arg11 + %arg8 {clamp} : vector<8xi4>, vector<8xi4>, vector<4xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<16xf16>, vector<8xf32>, vector<4xf32>, vector<16xbf16>, vector<8xf16>, vector<8xbf16>, vector<16xi8>, vector<8xi32>, vector<4xi32>, vector<16xui8>, vector<16xi4>, vector<8xi4>) -> (), sym_name = "wmma_to_rocdl"}> ({
  ^bb0(%arg0: vector<16xf16>, %arg1: vector<8xf32>, %arg2: vector<4xf32>, %arg3: vector<16xbf16>, %arg4: vector<8xf16>, %arg5: vector<8xbf16>, %arg6: vector<16xi8>, %arg7: vector<8xi32>, %arg8: vector<4xi32>, %arg9: vector<16xui8>, %arg10: vector<16xi4>, %arg11: vector<8xi4>):
    %0 = "amdgpu.wmma"(%arg0, %arg0, %arg1) <{k = 16 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<16xf16>, vector<16xf16>, vector<8xf32>) -> vector<8xf32>
    %1 = "amdgpu.wmma"(%arg0, %arg0, %arg2) <{k = 16 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<16xf16>, vector<16xf16>, vector<4xf32>) -> vector<4xf32>
    %2 = "amdgpu.wmma"(%arg3, %arg3, %arg1) <{k = 16 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<16xbf16>, vector<16xbf16>, vector<8xf32>) -> vector<8xf32>
    %3 = "amdgpu.wmma"(%arg3, %arg3, %arg2) <{k = 16 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<16xbf16>, vector<16xbf16>, vector<4xf32>) -> vector<4xf32>
    %4 = "amdgpu.wmma"(%arg0, %arg0, %arg0) <{k = 16 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 1 : i32}> : (vector<16xf16>, vector<16xf16>, vector<16xf16>) -> vector<16xf16>
    %5 = "amdgpu.wmma"(%arg0, %arg0, %arg4) <{k = 16 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<16xf16>, vector<16xf16>, vector<8xf16>) -> vector<8xf16>
    %6 = "amdgpu.wmma"(%arg3, %arg3, %arg3) <{k = 16 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 1 : i32}> : (vector<16xbf16>, vector<16xbf16>, vector<16xbf16>) -> vector<16xbf16>
    %7 = "amdgpu.wmma"(%arg3, %arg3, %arg5) <{k = 16 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<16xbf16>, vector<16xbf16>, vector<8xbf16>) -> vector<8xbf16>
    %8 = "amdgpu.wmma"(%arg6, %arg6, %arg7) <{clamp, k = 16 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<16xi8>, vector<16xi8>, vector<8xi32>) -> vector<8xi32>
    %9 = "amdgpu.wmma"(%arg9, %arg9, %arg8) <{clamp, k = 16 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32, unsignedA, unsignedB}> : (vector<16xui8>, vector<16xui8>, vector<4xi32>) -> vector<4xi32>
    %10 = "amdgpu.wmma"(%arg10, %arg10, %arg7) <{clamp, k = 16 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<16xi4>, vector<16xi4>, vector<8xi32>) -> vector<8xi32>
    %11 = "amdgpu.wmma"(%arg11, %arg11, %arg8) <{clamp, k = 16 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<8xi4>, vector<8xi4>, vector<4xi32>) -> vector<4xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
