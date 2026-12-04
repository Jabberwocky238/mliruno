#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.sparse_wmma`: MLIR wrapper for gfx12+ sparse wmma instructions
///
/// The `amdgpu.sparse_wmma` op is an MLIR wrapper around intrinsics for various
/// `swmmac` instructions in the AMDGPU architecture, which perform matrix
/// multiply-accumulate operations using 2:4 structured sparsity on matrix A
/// with dense matrices B, C, and D.
///
/// On gfx12, swmmac intrinsics support:
///   - M=N=16, K=32 and M=N=32, K=16 for f16, bf16, i8 and i4 sources
///   - M=N=16, K=64 for i4 sources
///
/// On gfx1250, swmmac intrinsics additionally support:
///   - M=N=16, K=64 for f16 and bf16 sources
///   - M=N=16, K=128 for f16, bf16 and i8 sources
///
/// The `sparseIdx` parameter contains packed indices identifying the positions
/// of non-zero elements in the 2:4 sparse matrix A. For 16-bit source data,
/// use `vector<4xi8>` (four 8-bit indices). For 8-bit source data, use
/// `vector<2xi16>` (two 16-bit indices).
///
/// `unsignedA` and `unsignedB` flag that the `int8` LLVM inputs are unsigned.
///
/// The `clamp` flag is used to saturate the output of type T to `numeric_limits<T>::max()`
/// in case of overflow.
///
/// Example:
/// ```mlir
///   %0 = amdgpu.sparse_wmma 16x16x32 %matA * %matB + %matC sparse(%idx : vector<4xi8>)
///     : vector<4xf16>, vector<8xf16>, vector<4xf32>
///
///   %1 = amdgpu.sparse_wmma 16x16x64 %matA * %matB + %matC sparse(%idx : vector<2xi16>)
///     : vector<8xi8>, vector<16xi8>, vector<4xi32>
///
///   %2 = amdgpu.sparse_wmma 16x16x64 %matA * %matB + %matC sparse(%idx : vector<2xi16>)
///     { unsignedA = 0 : i1, unsignedB = 1 : i1, clamp = 0 : i1 }
///     : vector<8xf8E4M3FNUZ>, vector<16xf8E4M3FNUZ>, vector<4xf32>
/// ```
#[mlir::op(
    "amdgpu.sparse_wmma",
    format = "custom<MNKDimensionList>($m, $n, $k) $sourceA `*` $sourceB `+` $destC `sparse` `(` $sparseIdx `:` type($sparseIdx) `)` attr-dict `:` type($sourceA) `,` type($sourceB) `,` type($destC)",
    results(dest_d),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "unsignedA" = C::Unit,
        "unsignedB" = C::Unit,
        "reuseA" = C::Unit,
        "reuseB" = C::Unit,
        "clamp" = C::Unit,
        "wave64" = C::Unit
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
                Tp::Elem(&Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                )),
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
                    Some(4),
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
                    Tp::Float(FloatKind::F8E4M3FNUZ),
                    Tp::Float(FloatKind::F8E5M2FNUZ)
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
                Tp::Elem(&Tp::Float(FloatKind::BF16)),
                Tp::Or(&[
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
                Tp::Elem(&Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                )),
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
                Tp::Elem(&Tp::Int(
                    Some(4),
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
                        16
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
                    Tp::Float(FloatKind::F8E4M3FNUZ),
                    Tp::Float(FloatKind::F8E5M2FNUZ)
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
                        64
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
                        8
                    )
                ])
            ])
        ]),
        "sparseIdx" = Tp::And(&[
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
                        8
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
pub struct SparseWMMAOp<'a> {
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
    #[attr(name = "unsignedA")]
    pub unsigned_a: bool,
    #[attr(name = "unsignedB")]
    pub unsigned_b: bool,
    #[attr(name = "reuseA")]
    pub reuse_a: bool,
    #[attr(name = "reuseB")]
    pub reuse_b: bool,
    pub clamp: bool,
    pub wave64: bool,
    pub source_a_ty: Type<'a>,
    pub source_b_ty: Type<'a>,
    pub sparse_idx_ty: Type<'a>,
    pub dest_d: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sparse_wmma_upstream {
            input: r#"func.func @rocdl.swmmac(
  %v64i8 : vector<64xi8>, %v64f8 : vector<64xf8E4M3FN>, %v64bf8 : vector<64xf8E5M2>,
  %v32f16 : vector<32xf16>, %v32bf16 : vector<32xbf16>, %v32i8 : vector<32xi8>, %v32i4 : vector<32xi4>, %v32f8 : vector<32xf8E4M3FN>, %v32bf8 : vector<32xf8E5M2>,
  %v16f16 : vector<16xf16>, %v16bf16 : vector<16xbf16>, %v16f8 : vector<16xf8E4M3FN>, %v16bf8 : vector<16xf8E5M2>,
  %v8f32 : vector<8xf32>, %v8i32 : vector<8xi32>, %v8f16 : vector<8xf16>, %v8bf16 : vector<8xbf16>, %v8i8 : vector<8xi8>, %v8i4 : vector<8xi4>,
  %idx : vector<4xi8>) {

  %w32_11 = amdgpu.sparse_wmma 16x16x64 %v16f16 * %v32f16 + %v8f32 sparse(%idx : vector<4xi8>) {unsignedA, unsignedB, reuseA, reuseB} : vector<16xf16>, vector<32xf16>, vector<8xf32>

  %w32_12 = amdgpu.sparse_wmma 16x16x64 %v16bf16 * %v32bf16 + %v8f32 sparse(%idx : vector<4xi8>) {unsignedA, unsignedB, reuseA, reuseB} : vector<16xbf16>, vector<32xbf16>, vector<8xf32>

  %w32_13 = amdgpu.sparse_wmma 16x16x64 %v16f16 * %v32f16 + %v8f16 sparse(%idx : vector<4xi8>) {unsignedA, unsignedB, reuseA, reuseB} : vector<16xf16>, vector<32xf16>, vector<8xf16>

  %w32_14 = amdgpu.sparse_wmma 16x16x64 %v16bf16 * %v32bf16 + %v8bf16 sparse(%idx : vector<4xi8>) {unsignedA, unsignedB, reuseA, reuseB} : vector<16xbf16>, vector<32xbf16>, vector<8xbf16>
 
  %w32_16 = amdgpu.sparse_wmma 16x16x128 %v32f8 * %v64f8 + %v8f32 sparse(%idx : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf32>

  %w32_17 = amdgpu.sparse_wmma 16x16x128 %v32f8 * %v64bf8 + %v8f32 sparse(%idx : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf32>

  %w32_18 = amdgpu.sparse_wmma 16x16x128 %v32bf8 * %v64f8 + %v8f32 sparse(%idx : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf32>

  %w32_19 = amdgpu.sparse_wmma 16x16x128 %v32bf8 * %v64bf8 + %v8f32 sparse(%idx : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf32>

  %w32_20 = amdgpu.sparse_wmma 16x16x128 %v32f8 * %v64f8 + %v8f16 sparse(%idx : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf16>

  %w32_21 = amdgpu.sparse_wmma 16x16x128 %v32f8 * %v64bf8 + %v8f16 sparse(%idx : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf16>

  %w32_22 = amdgpu.sparse_wmma 16x16x128 %v32bf8 * %v64f8 + %v8f16 sparse(%idx : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf16>

  %w32_23 = amdgpu.sparse_wmma 16x16x128 %v32bf8 * %v64bf8 + %v8f16 sparse(%idx : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf16>

  %w32_24 = amdgpu.sparse_wmma 16x16x128 %v32i8 * %v64i8 + %v8i32 sparse(%idx : vector<4xi8>) {unsignedA, unsignedB, reuseA, reuseB, clamp} : vector<32xi8>, vector<64xi8>, vector<8xi32>
  func.return
}
"#,
            custom: r#"module {
  func.func @rocdl.swmmac(%arg0: vector<64xi8>, %arg1: vector<64xf8E4M3FN>, %arg2: vector<64xf8E5M2>, %arg3: vector<32xf16>, %arg4: vector<32xbf16>, %arg5: vector<32xi8>, %arg6: vector<32xi4>, %arg7: vector<32xf8E4M3FN>, %arg8: vector<32xf8E5M2>, %arg9: vector<16xf16>, %arg10: vector<16xbf16>, %arg11: vector<16xf8E4M3FN>, %arg12: vector<16xf8E5M2>, %arg13: vector<8xf32>, %arg14: vector<8xi32>, %arg15: vector<8xf16>, %arg16: vector<8xbf16>, %arg17: vector<8xi8>, %arg18: vector<8xi4>, %arg19: vector<4xi8>) {
    %0 = amdgpu.sparse_wmma 16x16x64 %arg9 * %arg3 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB, unsignedA, unsignedB} : vector<16xf16>, vector<32xf16>, vector<8xf32>
    %1 = amdgpu.sparse_wmma 16x16x64 %arg10 * %arg4 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB, unsignedA, unsignedB} : vector<16xbf16>, vector<32xbf16>, vector<8xf32>
    %2 = amdgpu.sparse_wmma 16x16x64 %arg9 * %arg3 + %arg15 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB, unsignedA, unsignedB} : vector<16xf16>, vector<32xf16>, vector<8xf16>
    %3 = amdgpu.sparse_wmma 16x16x64 %arg10 * %arg4 + %arg16 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB, unsignedA, unsignedB} : vector<16xbf16>, vector<32xbf16>, vector<8xbf16>
    %4 = amdgpu.sparse_wmma 16x16x128 %arg7 * %arg1 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf32>
    %5 = amdgpu.sparse_wmma 16x16x128 %arg7 * %arg2 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf32>
    %6 = amdgpu.sparse_wmma 16x16x128 %arg8 * %arg1 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf32>
    %7 = amdgpu.sparse_wmma 16x16x128 %arg8 * %arg2 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf32>
    %8 = amdgpu.sparse_wmma 16x16x128 %arg7 * %arg1 + %arg15 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf16>
    %9 = amdgpu.sparse_wmma 16x16x128 %arg7 * %arg2 + %arg15 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf16>
    %10 = amdgpu.sparse_wmma 16x16x128 %arg8 * %arg1 + %arg15 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf16>
    %11 = amdgpu.sparse_wmma 16x16x128 %arg8 * %arg2 + %arg15 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf16>
    %12 = amdgpu.sparse_wmma 16x16x128 %arg5 * %arg0 + %arg14 sparse(%arg19 : vector<4xi8>) {clamp, reuseA, reuseB, unsignedA, unsignedB} : vector<32xi8>, vector<64xi8>, vector<8xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<64xi8>, vector<64xf8E4M3FN>, vector<64xf8E5M2>, vector<32xf16>, vector<32xbf16>, vector<32xi8>, vector<32xi4>, vector<32xf8E4M3FN>, vector<32xf8E5M2>, vector<16xf16>, vector<16xbf16>, vector<16xf8E4M3FN>, vector<16xf8E5M2>, vector<8xf32>, vector<8xi32>, vector<8xf16>, vector<8xbf16>, vector<8xi8>, vector<8xi4>, vector<4xi8>) -> (), sym_name = "rocdl.swmmac"}> ({
  ^bb0(%arg0: vector<64xi8>, %arg1: vector<64xf8E4M3FN>, %arg2: vector<64xf8E5M2>, %arg3: vector<32xf16>, %arg4: vector<32xbf16>, %arg5: vector<32xi8>, %arg6: vector<32xi4>, %arg7: vector<32xf8E4M3FN>, %arg8: vector<32xf8E5M2>, %arg9: vector<16xf16>, %arg10: vector<16xbf16>, %arg11: vector<16xf8E4M3FN>, %arg12: vector<16xf8E5M2>, %arg13: vector<8xf32>, %arg14: vector<8xi32>, %arg15: vector<8xf16>, %arg16: vector<8xbf16>, %arg17: vector<8xi8>, %arg18: vector<8xi4>, %arg19: vector<4xi8>):
    %0 = "amdgpu.sparse_wmma"(%arg9, %arg3, %arg13, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<16xf16>, vector<32xf16>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %1 = "amdgpu.sparse_wmma"(%arg10, %arg4, %arg13, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<16xbf16>, vector<32xbf16>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %2 = "amdgpu.sparse_wmma"(%arg9, %arg3, %arg15, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<16xf16>, vector<32xf16>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %3 = "amdgpu.sparse_wmma"(%arg10, %arg4, %arg16, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<16xbf16>, vector<32xbf16>, vector<8xbf16>, vector<4xi8>) -> vector<8xbf16>
    %4 = "amdgpu.sparse_wmma"(%arg7, %arg1, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %5 = "amdgpu.sparse_wmma"(%arg7, %arg2, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %6 = "amdgpu.sparse_wmma"(%arg8, %arg1, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %7 = "amdgpu.sparse_wmma"(%arg8, %arg2, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %8 = "amdgpu.sparse_wmma"(%arg7, %arg1, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %9 = "amdgpu.sparse_wmma"(%arg7, %arg2, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %10 = "amdgpu.sparse_wmma"(%arg8, %arg1, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %11 = "amdgpu.sparse_wmma"(%arg8, %arg2, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %12 = "amdgpu.sparse_wmma"(%arg5, %arg0, %arg14, %arg19) <{clamp, k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<32xi8>, vector<64xi8>, vector<8xi32>, vector<4xi8>) -> vector<8xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sparse_wmma_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<64xi8>, vector<64xf8E4M3FN>, vector<64xf8E5M2>, vector<32xf16>, vector<32xbf16>, vector<32xi8>, vector<32xi4>, vector<32xf8E4M3FN>, vector<32xf8E5M2>, vector<16xf16>, vector<16xbf16>, vector<16xf8E4M3FN>, vector<16xf8E5M2>, vector<8xf32>, vector<8xi32>, vector<8xf16>, vector<8xbf16>, vector<8xi8>, vector<8xi4>, vector<4xi8>) -> (), sym_name = "rocdl.swmmac"}> ({
  ^bb0(%arg0: vector<64xi8>, %arg1: vector<64xf8E4M3FN>, %arg2: vector<64xf8E5M2>, %arg3: vector<32xf16>, %arg4: vector<32xbf16>, %arg5: vector<32xi8>, %arg6: vector<32xi4>, %arg7: vector<32xf8E4M3FN>, %arg8: vector<32xf8E5M2>, %arg9: vector<16xf16>, %arg10: vector<16xbf16>, %arg11: vector<16xf8E4M3FN>, %arg12: vector<16xf8E5M2>, %arg13: vector<8xf32>, %arg14: vector<8xi32>, %arg15: vector<8xf16>, %arg16: vector<8xbf16>, %arg17: vector<8xi8>, %arg18: vector<8xi4>, %arg19: vector<4xi8>):
    %0 = "amdgpu.sparse_wmma"(%arg9, %arg3, %arg13, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseB, unsignedA, unsignedB}> : (vector<16xf16>, vector<32xf16>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %1 = "amdgpu.sparse_wmma"(%arg10, %arg4, %arg13, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<16xbf16>, vector<32xbf16>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %2 = "amdgpu.sparse_wmma"(%arg9, %arg3, %arg15, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<16xf16>, vector<32xf16>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %3 = "amdgpu.sparse_wmma"(%arg10, %arg4, %arg16, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<16xbf16>, vector<32xbf16>, vector<8xbf16>, vector<4xi8>) -> vector<8xbf16>
    %4 = "amdgpu.sparse_wmma"(%arg7, %arg1, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %5 = "amdgpu.sparse_wmma"(%arg7, %arg2, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %6 = "amdgpu.sparse_wmma"(%arg8, %arg1, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %7 = "amdgpu.sparse_wmma"(%arg8, %arg2, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %8 = "amdgpu.sparse_wmma"(%arg7, %arg1, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %9 = "amdgpu.sparse_wmma"(%arg7, %arg2, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %10 = "amdgpu.sparse_wmma"(%arg8, %arg1, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %11 = "amdgpu.sparse_wmma"(%arg8, %arg2, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %12 = "amdgpu.sparse_wmma"(%arg5, %arg0, %arg14, %arg19) <{clamp, k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<32xi8>, vector<64xi8>, vector<8xi32>, vector<4xi8>) -> vector<8xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @rocdl.swmmac(%arg0: vector<64xi8>, %arg1: vector<64xf8E4M3FN>, %arg2: vector<64xf8E5M2>, %arg3: vector<32xf16>, %arg4: vector<32xbf16>, %arg5: vector<32xi8>, %arg6: vector<32xi4>, %arg7: vector<32xf8E4M3FN>, %arg8: vector<32xf8E5M2>, %arg9: vector<16xf16>, %arg10: vector<16xbf16>, %arg11: vector<16xf8E4M3FN>, %arg12: vector<16xf8E5M2>, %arg13: vector<8xf32>, %arg14: vector<8xi32>, %arg15: vector<8xf16>, %arg16: vector<8xbf16>, %arg17: vector<8xi8>, %arg18: vector<8xi4>, %arg19: vector<4xi8>) {
    %0 = amdgpu.sparse_wmma 16x16x64 %arg9 * %arg3 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseB, unsignedA, unsignedB} : vector<16xf16>, vector<32xf16>, vector<8xf32>
    %1 = amdgpu.sparse_wmma 16x16x64 %arg10 * %arg4 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB, unsignedA, unsignedB} : vector<16xbf16>, vector<32xbf16>, vector<8xf32>
    %2 = amdgpu.sparse_wmma 16x16x64 %arg9 * %arg3 + %arg15 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB, unsignedA, unsignedB} : vector<16xf16>, vector<32xf16>, vector<8xf16>
    %3 = amdgpu.sparse_wmma 16x16x64 %arg10 * %arg4 + %arg16 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB, unsignedA, unsignedB} : vector<16xbf16>, vector<32xbf16>, vector<8xbf16>
    %4 = amdgpu.sparse_wmma 16x16x128 %arg7 * %arg1 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf32>
    %5 = amdgpu.sparse_wmma 16x16x128 %arg7 * %arg2 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf32>
    %6 = amdgpu.sparse_wmma 16x16x128 %arg8 * %arg1 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf32>
    %7 = amdgpu.sparse_wmma 16x16x128 %arg8 * %arg2 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf32>
    %8 = amdgpu.sparse_wmma 16x16x128 %arg7 * %arg1 + %arg15 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf16>
    %9 = amdgpu.sparse_wmma 16x16x128 %arg7 * %arg2 + %arg15 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf16>
    %10 = amdgpu.sparse_wmma 16x16x128 %arg8 * %arg1 + %arg15 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf16>
    %11 = amdgpu.sparse_wmma 16x16x128 %arg8 * %arg2 + %arg15 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf16>
    %12 = amdgpu.sparse_wmma 16x16x128 %arg5 * %arg0 + %arg14 sparse(%arg19 : vector<4xi8>) {clamp, reuseA, reuseB, unsignedA, unsignedB} : vector<32xi8>, vector<64xi8>, vector<8xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<64xi8>, vector<64xf8E4M3FN>, vector<64xf8E5M2>, vector<32xf16>, vector<32xbf16>, vector<32xi8>, vector<32xi4>, vector<32xf8E4M3FN>, vector<32xf8E5M2>, vector<16xf16>, vector<16xbf16>, vector<16xf8E4M3FN>, vector<16xf8E5M2>, vector<8xf32>, vector<8xi32>, vector<8xf16>, vector<8xbf16>, vector<8xi8>, vector<8xi4>, vector<4xi8>) -> (), sym_name = "rocdl.swmmac"}> ({
  ^bb0(%arg0: vector<64xi8>, %arg1: vector<64xf8E4M3FN>, %arg2: vector<64xf8E5M2>, %arg3: vector<32xf16>, %arg4: vector<32xbf16>, %arg5: vector<32xi8>, %arg6: vector<32xi4>, %arg7: vector<32xf8E4M3FN>, %arg8: vector<32xf8E5M2>, %arg9: vector<16xf16>, %arg10: vector<16xbf16>, %arg11: vector<16xf8E4M3FN>, %arg12: vector<16xf8E5M2>, %arg13: vector<8xf32>, %arg14: vector<8xi32>, %arg15: vector<8xf16>, %arg16: vector<8xbf16>, %arg17: vector<8xi8>, %arg18: vector<8xi4>, %arg19: vector<4xi8>):
    %0 = "amdgpu.sparse_wmma"(%arg9, %arg3, %arg13, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseB, unsignedA, unsignedB}> : (vector<16xf16>, vector<32xf16>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %1 = "amdgpu.sparse_wmma"(%arg10, %arg4, %arg13, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<16xbf16>, vector<32xbf16>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %2 = "amdgpu.sparse_wmma"(%arg9, %arg3, %arg15, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<16xf16>, vector<32xf16>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %3 = "amdgpu.sparse_wmma"(%arg10, %arg4, %arg16, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<16xbf16>, vector<32xbf16>, vector<8xbf16>, vector<4xi8>) -> vector<8xbf16>
    %4 = "amdgpu.sparse_wmma"(%arg7, %arg1, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %5 = "amdgpu.sparse_wmma"(%arg7, %arg2, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %6 = "amdgpu.sparse_wmma"(%arg8, %arg1, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %7 = "amdgpu.sparse_wmma"(%arg8, %arg2, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %8 = "amdgpu.sparse_wmma"(%arg7, %arg1, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %9 = "amdgpu.sparse_wmma"(%arg7, %arg2, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %10 = "amdgpu.sparse_wmma"(%arg8, %arg1, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %11 = "amdgpu.sparse_wmma"(%arg8, %arg2, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %12 = "amdgpu.sparse_wmma"(%arg5, %arg0, %arg14, %arg19) <{clamp, k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<32xi8>, vector<64xi8>, vector<8xi32>, vector<4xi8>) -> vector<8xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sparse_wmma_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<64xi8>, vector<64xf8E4M3FN>, vector<64xf8E5M2>, vector<32xf16>, vector<32xbf16>, vector<32xi8>, vector<32xi4>, vector<32xf8E4M3FN>, vector<32xf8E5M2>, vector<16xf16>, vector<16xbf16>, vector<16xf8E4M3FN>, vector<16xf8E5M2>, vector<8xf32>, vector<8xi32>, vector<8xf16>, vector<8xbf16>, vector<8xi8>, vector<8xi4>, vector<4xi8>) -> (), sym_name = "rocdl.swmmac"}> ({
  ^bb0(%arg0: vector<64xi8>, %arg1: vector<64xf8E4M3FN>, %arg2: vector<64xf8E5M2>, %arg3: vector<32xf16>, %arg4: vector<32xbf16>, %arg5: vector<32xi8>, %arg6: vector<32xi4>, %arg7: vector<32xf8E4M3FN>, %arg8: vector<32xf8E5M2>, %arg9: vector<16xf16>, %arg10: vector<16xbf16>, %arg11: vector<16xf8E4M3FN>, %arg12: vector<16xf8E5M2>, %arg13: vector<8xf32>, %arg14: vector<8xi32>, %arg15: vector<8xf16>, %arg16: vector<8xbf16>, %arg17: vector<8xi8>, %arg18: vector<8xi4>, %arg19: vector<4xi8>):
    %0 = "amdgpu.sparse_wmma"(%arg9, %arg3, %arg13, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseA, unsignedA, unsignedB}> : (vector<16xf16>, vector<32xf16>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %1 = "amdgpu.sparse_wmma"(%arg10, %arg4, %arg13, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<16xbf16>, vector<32xbf16>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %2 = "amdgpu.sparse_wmma"(%arg9, %arg3, %arg15, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<16xf16>, vector<32xf16>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %3 = "amdgpu.sparse_wmma"(%arg10, %arg4, %arg16, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<16xbf16>, vector<32xbf16>, vector<8xbf16>, vector<4xi8>) -> vector<8xbf16>
    %4 = "amdgpu.sparse_wmma"(%arg7, %arg1, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %5 = "amdgpu.sparse_wmma"(%arg7, %arg2, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %6 = "amdgpu.sparse_wmma"(%arg8, %arg1, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %7 = "amdgpu.sparse_wmma"(%arg8, %arg2, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %8 = "amdgpu.sparse_wmma"(%arg7, %arg1, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %9 = "amdgpu.sparse_wmma"(%arg7, %arg2, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %10 = "amdgpu.sparse_wmma"(%arg8, %arg1, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %11 = "amdgpu.sparse_wmma"(%arg8, %arg2, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %12 = "amdgpu.sparse_wmma"(%arg5, %arg0, %arg14, %arg19) <{clamp, k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<32xi8>, vector<64xi8>, vector<8xi32>, vector<4xi8>) -> vector<8xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @rocdl.swmmac(%arg0: vector<64xi8>, %arg1: vector<64xf8E4M3FN>, %arg2: vector<64xf8E5M2>, %arg3: vector<32xf16>, %arg4: vector<32xbf16>, %arg5: vector<32xi8>, %arg6: vector<32xi4>, %arg7: vector<32xf8E4M3FN>, %arg8: vector<32xf8E5M2>, %arg9: vector<16xf16>, %arg10: vector<16xbf16>, %arg11: vector<16xf8E4M3FN>, %arg12: vector<16xf8E5M2>, %arg13: vector<8xf32>, %arg14: vector<8xi32>, %arg15: vector<8xf16>, %arg16: vector<8xbf16>, %arg17: vector<8xi8>, %arg18: vector<8xi4>, %arg19: vector<4xi8>) {
    %0 = amdgpu.sparse_wmma 16x16x64 %arg9 * %arg3 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseA, unsignedA, unsignedB} : vector<16xf16>, vector<32xf16>, vector<8xf32>
    %1 = amdgpu.sparse_wmma 16x16x64 %arg10 * %arg4 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB, unsignedA, unsignedB} : vector<16xbf16>, vector<32xbf16>, vector<8xf32>
    %2 = amdgpu.sparse_wmma 16x16x64 %arg9 * %arg3 + %arg15 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB, unsignedA, unsignedB} : vector<16xf16>, vector<32xf16>, vector<8xf16>
    %3 = amdgpu.sparse_wmma 16x16x64 %arg10 * %arg4 + %arg16 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB, unsignedA, unsignedB} : vector<16xbf16>, vector<32xbf16>, vector<8xbf16>
    %4 = amdgpu.sparse_wmma 16x16x128 %arg7 * %arg1 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf32>
    %5 = amdgpu.sparse_wmma 16x16x128 %arg7 * %arg2 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf32>
    %6 = amdgpu.sparse_wmma 16x16x128 %arg8 * %arg1 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf32>
    %7 = amdgpu.sparse_wmma 16x16x128 %arg8 * %arg2 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf32>
    %8 = amdgpu.sparse_wmma 16x16x128 %arg7 * %arg1 + %arg15 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf16>
    %9 = amdgpu.sparse_wmma 16x16x128 %arg7 * %arg2 + %arg15 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf16>
    %10 = amdgpu.sparse_wmma 16x16x128 %arg8 * %arg1 + %arg15 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf16>
    %11 = amdgpu.sparse_wmma 16x16x128 %arg8 * %arg2 + %arg15 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf16>
    %12 = amdgpu.sparse_wmma 16x16x128 %arg5 * %arg0 + %arg14 sparse(%arg19 : vector<4xi8>) {clamp, reuseA, reuseB, unsignedA, unsignedB} : vector<32xi8>, vector<64xi8>, vector<8xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<64xi8>, vector<64xf8E4M3FN>, vector<64xf8E5M2>, vector<32xf16>, vector<32xbf16>, vector<32xi8>, vector<32xi4>, vector<32xf8E4M3FN>, vector<32xf8E5M2>, vector<16xf16>, vector<16xbf16>, vector<16xf8E4M3FN>, vector<16xf8E5M2>, vector<8xf32>, vector<8xi32>, vector<8xf16>, vector<8xbf16>, vector<8xi8>, vector<8xi4>, vector<4xi8>) -> (), sym_name = "rocdl.swmmac"}> ({
  ^bb0(%arg0: vector<64xi8>, %arg1: vector<64xf8E4M3FN>, %arg2: vector<64xf8E5M2>, %arg3: vector<32xf16>, %arg4: vector<32xbf16>, %arg5: vector<32xi8>, %arg6: vector<32xi4>, %arg7: vector<32xf8E4M3FN>, %arg8: vector<32xf8E5M2>, %arg9: vector<16xf16>, %arg10: vector<16xbf16>, %arg11: vector<16xf8E4M3FN>, %arg12: vector<16xf8E5M2>, %arg13: vector<8xf32>, %arg14: vector<8xi32>, %arg15: vector<8xf16>, %arg16: vector<8xbf16>, %arg17: vector<8xi8>, %arg18: vector<8xi4>, %arg19: vector<4xi8>):
    %0 = "amdgpu.sparse_wmma"(%arg9, %arg3, %arg13, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseA, unsignedA, unsignedB}> : (vector<16xf16>, vector<32xf16>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %1 = "amdgpu.sparse_wmma"(%arg10, %arg4, %arg13, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<16xbf16>, vector<32xbf16>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %2 = "amdgpu.sparse_wmma"(%arg9, %arg3, %arg15, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<16xf16>, vector<32xf16>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %3 = "amdgpu.sparse_wmma"(%arg10, %arg4, %arg16, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<16xbf16>, vector<32xbf16>, vector<8xbf16>, vector<4xi8>) -> vector<8xbf16>
    %4 = "amdgpu.sparse_wmma"(%arg7, %arg1, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %5 = "amdgpu.sparse_wmma"(%arg7, %arg2, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %6 = "amdgpu.sparse_wmma"(%arg8, %arg1, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %7 = "amdgpu.sparse_wmma"(%arg8, %arg2, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %8 = "amdgpu.sparse_wmma"(%arg7, %arg1, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %9 = "amdgpu.sparse_wmma"(%arg7, %arg2, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %10 = "amdgpu.sparse_wmma"(%arg8, %arg1, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %11 = "amdgpu.sparse_wmma"(%arg8, %arg2, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %12 = "amdgpu.sparse_wmma"(%arg5, %arg0, %arg14, %arg19) <{clamp, k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<32xi8>, vector<64xi8>, vector<8xi32>, vector<4xi8>) -> vector<8xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sparse_wmma_variant4_hand_cover_0 {
            input: r#"func.func @f(%a: vector<4xf16>, %b: vector<8xf16>, %c: vector<4xf32>, %idx: vector<4xi8>) -> vector<4xf32> {
  %0 = amdgpu.sparse_wmma 16x16x32 %a * %b + %c sparse(%idx : vector<4xi8>) {wave64} : vector<4xf16>, vector<8xf16>, vector<4xf32>
  return %0 : vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @f(%arg0: vector<4xf16>, %arg1: vector<8xf16>, %arg2: vector<4xf32>, %arg3: vector<4xi8>) -> vector<4xf32> {
    %0 = amdgpu.sparse_wmma 16x16x32 %arg0 * %arg1 + %arg2 sparse(%arg3 : vector<4xi8>) {wave64} : vector<4xf16>, vector<8xf16>, vector<4xf32>
    return %0 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf16>, vector<8xf16>, vector<4xf32>, vector<4xi8>) -> vector<4xf32>, sym_name = "f"}> ({
  ^bb0(%arg0: vector<4xf16>, %arg1: vector<8xf16>, %arg2: vector<4xf32>, %arg3: vector<4xi8>):
    %0 = "amdgpu.sparse_wmma"(%arg0, %arg1, %arg2, %arg3) <{k = 32 : i32, m = 16 : i32, n = 16 : i32, wave64}> : (vector<4xf16>, vector<8xf16>, vector<4xf32>, vector<4xi8>) -> vector<4xf32>
    "func.return"(%0) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
