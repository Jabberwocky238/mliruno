#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.sparse_mfma`: MLIR wrapper for CDNA sparse mfma (smfmac) instructions
///
/// The `amdgpu.sparse_mfma` op is an MLIR wrapper around intrinsics for various
/// `smfmac` instructions in the AMDGPU architecture, which perform matrix
/// multiply-accumulate operations using 2:4 structured sparsity on matrix A
/// with dense matrices B, C, and D.
///
/// On gfx942, smfmac intrinsics support:
///   - M=N=16, K=32 and M=N=32, K=16 for f16 and bf16 sources
///   - M=N=16, K=64 and M=N=32, K=32 for i8 and fp8 sources
///
/// On gfx950, smfmac intrinsics additionally support:
///   - M=N=16, K=64 and M=N=32, K=32 for f16 and bf16 sources
///   - M=N=16, K=128 and M=N=32, K=64 for i8 and fp8 sources
///
/// The `sparseIdx` parameter contains packed 2-bit indices identifying which
/// of every 4 dense-K positions are non-zero in the 2:4 sparse matrix A.
/// The required `sparseIdx` type depends on the variant:
///   - gfx942 16-bit (`(m,k)` in `{(16,32), (32,16)}`): 8 bits per lane,
///     carried as `vector<4xi8>` (one 8-bit set per i8 element).
///   - gfx942 8-bit (`(m,k)` in `{(16,64), (32,32)}`) and gfx950 16-bit
///     (`(m,k)` in `{(16,64), (32,32)}`): 16 bits per lane, carried as
///     `vector<2xi16>` (one 16-bit set per i16 element).
///   - gfx950 8-bit (`(m,k)` in `{(16,128), (32,64)}`): 32 bits per lane (a
///     full VGPR with no internal set structure), carried as `i32`.
///
/// The `cbsz` and `abid` parameters select which index set within the VGPR is
/// used:
///   - gfx942 16-bit: `cbsz == 0` selects one of four 8-bit sets via
///     `abid[1:0]` (range `[0, 3]`); `cbsz != 0` selects the first set.
///   - gfx942 8-bit and gfx950 16-bit: `cbsz == 0` selects one of two 16-bit
///     sets via `abid[0]` (range `[0, 1]`); `cbsz != 0` selects the first set.
///   - gfx950 8-bit: hardware ignores both `cbsz` and `abid`; both must be 0.
///
/// Example:
/// ```mlir
///   %0 = amdgpu.sparse_mfma 16x16x32 %matA * %matB + %matC sparse(%idx : vector<4xi8>)
///     : vector<4xf16>, vector<8xf16>, vector<4xf32>
///
///   %1 = amdgpu.sparse_mfma 16x16x64 %matA * %matB + %matC sparse(%idx : vector<2xi16>)
///     : vector<8xi8>, vector<16xi8>, vector<4xi32>
///
///   %2 = amdgpu.sparse_mfma 16x16x64 %matA * %matB + %matC sparse(%idx : vector<2xi16>)
///     { cbsz = 0 : i32, abid = 1 : i32 }
///     : vector<8xf8E4M3FNUZ>, vector<16xf8E4M3FNUZ>, vector<4xf32>
///
///   %3 = amdgpu.sparse_mfma 16x16x128 %matA * %matB + %matC sparse(%idx : i32)
///     : vector<16xf8E4M3FN>, vector<32xf8E4M3FN>, vector<4xf32>
/// ```
#[mlir::op(
    "amdgpu.sparse_mfma",
    format = "custom<MNKDimensionList>($m, $n, $k) $sourceA `*` $sourceB `+` $destC `sparse` `(` $sparseIdx `:` type($sparseIdx) `)` attr-dict `:` type($sourceA) `,` type($sourceB) `,` type($destC)",
    results(dest_d),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "cbsz" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "abid" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    types(
        "sourceA" = Tp::Or(&[
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Float(FloatKind::F16)),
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
                Tp::Elem(&Tp::Float(FloatKind::BF16)),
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
                Tp::Elem(&Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                )),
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
                    Tp::Float(FloatKind::F8E4M3FNUZ),
                    Tp::Float(FloatKind::F8E5M2FNUZ)
                ])),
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
        ]),
        "sourceB" = Tp::Or(&[
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Float(FloatKind::F16)),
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
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Float(FloatKind::BF16)),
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
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                )),
                Tp::Or(&[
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
                    Tp::Float(FloatKind::F8E4M3FNUZ),
                    Tp::Float(FloatKind::F8E5M2FNUZ)
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        32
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
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                )),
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
        ]),
        "sparseIdx" = Tp::Or(&[
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                )),
                Tp::NumElements(
                    Cmp::Eq,
                    4
                )
            ]),
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Int(
                    Some(16),
                    Some(Sign::Signless)
                )),
                Tp::NumElements(
                    Cmp::Eq,
                    2
                )
            ]),
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )
        ]),
        "destD" = Tp::Or(&[
            Tp::And(&[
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
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                )),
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
pub struct SparseMFMAOp<'a> {
    #[slot(source_a_ty, name = "sourceA")]
    pub source_a: ValueId,
    #[slot(source_b_ty, name = "sourceB")]
    pub source_b: ValueId,
    #[slot(dest_d, name = "destC")]
    pub dest_c: ValueId,
    #[slot(sparse_idx_ty, name = "sparseIdx")]
    pub sparse_idx: ValueId,
    #[attr(int = "i32")]
    pub m: Attribute<'a>,
    #[attr(int = "i32")]
    pub n: Attribute<'a>,
    #[attr(int = "i32")]
    pub k: Attribute<'a>,
    #[attr(int = "i32", default = "0")]
    pub cbsz: Option<Attribute<'a>>,
    #[attr(int = "i32", default = "0")]
    pub abid: Option<Attribute<'a>>,
    pub source_a_ty: Type<'a>,
    pub source_b_ty: Type<'a>,
    pub sparse_idx_ty: Type<'a>,
    pub dest_d: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sparse_mfma_doc {
            input: r#"func.func @f(%matA: vector<4xf16>, %matB: vector<8xf16>, %matC: vector<4xf32>, %idx: vector<4xi8>) {
    %0 = amdgpu.sparse_mfma 16x16x32 %matA * %matB + %matC sparse(%idx : vector<4xi8>)
      : vector<4xf16>, vector<8xf16>, vector<4xf32>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: vector<4xf16>, %arg1: vector<8xf16>, %arg2: vector<4xf32>, %arg3: vector<4xi8>) {
    %0 = amdgpu.sparse_mfma 16x16x32 %arg0 * %arg1 + %arg2 sparse(%arg3 : vector<4xi8>) : vector<4xf16>, vector<8xf16>, vector<4xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf16>, vector<8xf16>, vector<4xf32>, vector<4xi8>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<4xf16>, %arg1: vector<8xf16>, %arg2: vector<4xf32>, %arg3: vector<4xi8>):
    %0 = "amdgpu.sparse_mfma"(%arg0, %arg1, %arg2, %arg3) <{abid = 0 : i32, cbsz = 0 : i32, k = 32 : i32, m = 16 : i32, n = 16 : i32}> : (vector<4xf16>, vector<8xf16>, vector<4xf32>, vector<4xi8>) -> vector<4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
