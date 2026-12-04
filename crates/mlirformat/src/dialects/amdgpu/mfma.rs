#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.mfma`: MLIR wrapper for CDNA mfma instructions
///
/// The `amdgpu.mfma` op is an MLIR wrapper around intrinsics
/// for various `mfma` instructions in the CDNA architecture, which perform
/// multiple outer products in order to allow fast matrix multiplication.
///
/// The wrapper will select an appropriate `mfma` instruction, if one is available,
/// based on the provided `m`, `k`, `n`, and `nBlks` attributes, along with the
/// types of the source and destination arguments.
///
/// For information on the layouts of the input and output matrices (which are stored
/// in `sourceA`, `sourceB`, `destC`, and `destD`), see the CDNA ISA documentation.
///
/// The `cbsz`, `abid`, and `blgp` parameters control how the lanes of the wave
/// are permuted when matrix data is being loaded: `blgp` can be any number of
/// fixed permutations, `cbsz` specifies the log_2 of the number of chunks the lanes
/// holding sourceA are split into, and `abid` selects one of those chunks.
///
/// Note, this wrapper allows specifying `vector<4Kxi8>` arguments to MFMA
/// intrinsics that take an integer type of width `4K`. For example,
/// one can provide a vector<4xi8> as an argument to an MFMA instruction that
/// logically takes 4 i8s but whose intrinsics are specified to take an i32.
/// In these cases, the bytes in the vector will be concatenated in little-endian
/// order (that is, v[0] will go to arg[7:0], v[1] to arg[15:8] and so on).
///
/// The negateA, negateB, and negateC flags are only supported for double-precision
/// operations on gfx94x.
///
/// Example:
/// ```mlir
///   %0 = amdgpu.mfma 16x16x16 %matA * %matB + %matC
///     : vector<4xf16>, vector<4xf16>, vector<4xf32>
///
///   %1 = amdgpu.mfma 32x32x1 %matD * %matE + %matF
///     { abid = 1 : i32, cbsz = 1 : i32, blocks = 2 : i32 }
///     blgp = bcast_second_32 : f32, f32, vector<32xf32>
/// ```
#[mlir::op(
    "amdgpu.mfma",
    format = "custom<MNKDimensionList>($m, $n, $k) $sourceA `*` $sourceB `+` $destC attr-dict `blgp` `=` $blgp `:` type($sourceA) `,` type($sourceB) `,` type($destC)",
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
        },
        "blgp" = C::Dialect("rocdl.mfma_perm_b"),
        "reducePrecision" = C::Unit,
        "negateA" = C::Unit,
        "negateB" = C::Unit,
        "negateC" = C::Unit
    ),
    types(
        "sourceA" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            ),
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
                        2
                    ),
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
                    Tp::Float(FloatKind::F8E5M2FNUZ),
                    Tp::Float(FloatKind::F8E4M3FNUZ)
                ])),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                )
            ]),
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
                Tp::Or(&[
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
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            ),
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
                        2
                    ),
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
                    Tp::Float(FloatKind::F8E5M2FNUZ),
                    Tp::Float(FloatKind::F8E4M3FNUZ)
                ])),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                )
            ]),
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
                Tp::Or(&[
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
        "destC" = Tp::Or(&[
            Tp::Float(FloatKind::F64),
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
                Tp::Elem(&Tp::Float(FloatKind::F64)),
                Tp::NumElements(
                    Cmp::Eq,
                    4
                )
            ])
        ]),
        "destD" = Tp::Or(&[
            Tp::Float(FloatKind::F64),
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
                Tp::Elem(&Tp::Float(FloatKind::F64)),
                Tp::NumElements(
                    Cmp::Eq,
                    4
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
pub struct MFMAOp<'a> {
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
    #[attr(int = "i32", default = "1")]
    pub blocks: Option<Attribute<'a>>,
    #[attr(int = "i32", default = "0")]
    pub cbsz: Option<Attribute<'a>>,
    #[attr(int = "i32", default = "0")]
    pub abid: Option<Attribute<'a>>,
    #[attr(dialect = "rocdl<mfma_perm_b", default = "none")]
    pub blgp: Option<Attribute<'a>>,
    #[attr(name = "reducePrecision")]
    pub reduce_precision: bool,
    #[attr(name = "negateA")]
    pub negate_a: bool,
    #[attr(name = "negateB")]
    pub negate_b: bool,
    #[attr(name = "negateC")]
    pub negate_c: bool,
    pub source_a_ty: Type<'a>,
    pub source_b_ty: Type<'a>,
    pub dest_d: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mfma_doc {
            input: r#"func.func @f(%matD: f32, %matE: f32, %matF: vector<32xf32>) {
    %1 = amdgpu.mfma 32x32x1 %matD * %matE + %matF
      { abid = 1 : i32, cbsz = 1 : i32, blocks = 2 : i32 }
      blgp = bcast_second_32 : f32, f32, vector<32xf32>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32, %arg1: f32, %arg2: vector<32xf32>) {
    %0 = amdgpu.mfma 32x32x1 %arg0 * %arg1 + %arg2 {abid = 1 : i32, blocks = 2 : i32, cbsz = 1 : i32} blgp = bcast_second_32 : f32, f32, vector<32xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32, vector<32xf32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32, %arg1: f32, %arg2: vector<32xf32>):
    %0 = "amdgpu.mfma"(%arg0, %arg1, %arg2) <{abid = 1 : i32, blgp = #rocdl<mfma_perm_b bcast_second_32>, blocks = 2 : i32, cbsz = 1 : i32, k = 1 : i32, m = 32 : i32, n = 32 : i32}> : (f32, f32, vector<32xf32>) -> vector<32xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mfma_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32, vector<32xf32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32, %arg1: f32, %arg2: vector<32xf32>):
    %0 = "amdgpu.mfma"(%arg0, %arg1, %arg2) <{abid = 1 : i32, blgp = #rocdl<mfma_perm_b bcast_second_32>, blocks = 2 : i32, cbsz = 1 : i32, k = 1 : i32, m = 32 : i32, n = 32 : i32, reducePrecision = unit}> : (f32, f32, vector<32xf32>) -> vector<32xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: f32, %arg1: f32, %arg2: vector<32xf32>) {
    %0 = amdgpu.mfma 32x32x1 %arg0 * %arg1 + %arg2 {abid = 1 : i32, blocks = 2 : i32, cbsz = 1 : i32, reducePrecision} blgp = bcast_second_32 : f32, f32, vector<32xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32, vector<32xf32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32, %arg1: f32, %arg2: vector<32xf32>):
    %0 = "amdgpu.mfma"(%arg0, %arg1, %arg2) <{abid = 1 : i32, blgp = #rocdl<mfma_perm_b bcast_second_32>, blocks = 2 : i32, cbsz = 1 : i32, k = 1 : i32, m = 32 : i32, n = 32 : i32, reducePrecision}> : (f32, f32, vector<32xf32>) -> vector<32xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mfma_variant_hand_cover_0 {
            input: r#"func.func @f(%a: f64, %c: vector<4xf64>) -> vector<4xf64> {
  %0 = amdgpu.mfma 16x16x4 %a * %a + %c {blocks = 1 : i32, abid = 0 : i32, cbsz = 0 : i32, negateA, negateB, negateC} blgp = none : f64, f64, vector<4xf64>
  return %0 : vector<4xf64>
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f64, %arg1: vector<4xf64>) -> vector<4xf64> {
    %0 = amdgpu.mfma 16x16x4 %arg0 * %arg0 + %arg1 {negateA, negateB, negateC} blgp = none : f64, f64, vector<4xf64>
    return %0 : vector<4xf64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64, vector<4xf64>) -> vector<4xf64>, sym_name = "f"}> ({
  ^bb0(%arg0: f64, %arg1: vector<4xf64>):
    %0 = "amdgpu.mfma"(%arg0, %arg0, %arg1) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, blocks = 1 : i32, cbsz = 0 : i32, k = 4 : i32, m = 16 : i32, n = 16 : i32, negateA, negateB, negateC}> : (f64, f64, vector<4xf64>) -> vector<4xf64>
    "func.return"(%0) : (vector<4xf64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
