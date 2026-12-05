#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.load`: load a set of scattered data points from memory.
///
/// It (aka. load) load data per each lane. The output
///   describes the data being loaded at the subgroup level, so its size is
///   consistent with the number of lanes in a subgroup. When the chunk size
///   is larger than 2, the output vector is a 2D vector, with dim-0 correspoding
///   to lanes, and dim-1 corresponding to the chunk size loaded by each lane.
///   The mask operand masks out memory access so that it is safe to pass out-of-boundary
///   addresses/offsets as long as they are masked. Each mask element applies to one lane.
///
///   In lane level, the result is a 1D vector that represents the data to be loaded by
///   each lane. If size is not 1, size should be equal to the chunk size.
///
///   This operation serves as an anchor through which users assign a layout attribute
///   to govern computation distribution.
///
///   Arguments:
///
///   - `source`: represents the memory region to be loaded from, which can be either a
///       1D memref or pointer (ui64, ui32, i64 or i32).
///
///   - `offsets`: represents offsets from source.
///       offsets is a vector of `index` type and vector length is either the subgroup size
///       or 1 at lane level. scalar offset is also valid for lane level.
///
///   - `mask`: is a vector of `i1` type, which is used to mask out the memory access.
///       mask is a vector of size equal to the subgroup size, or 1 at lane level.
///       scalar mask is also valid for lane level.
///
///   - `chunk_size`: [optional] represents contiguous number of elements to load from per work item.
///
///   - `l1_hint`, `l2_hint`, `l3_hint`: [optional] cache hints for each level of cache.
///
///   - `layout`: [optional] Describes the expected layout of the `tensor_desc` operand or the result
///     of load. Only valid at workgroup and subgroup levels.
///
///   Results:
///   - `res`: represents loaded data
///
/// Example 1 (Subgroup level):
/// A variant accepts memref as base pointer or the source operand
/// could be a raw pointer (ui64, ui32, i64, i32).
/// ```mlir
///   %a = memref.alloc() : memref<1024xf32>
///   %offsets = vector.step : vector<16xindex>
///   %mask = vector.constant_mask [16]: vector<16xi1>
///   %val = xegpu.load %a[%offsets], %mask {l1_hint = #xegpu.cache_hint<cached>,
///                          l2_hint = #xegpu.cache_hint<cached>,
///                          l3_hint = #xegpu.cache_hint<cached>,
///                          layout = #xegpu.layout<lane_layout = [16], lane_data = [1]>}
///     : memref<1024xf32>, vector<16xi1>, vector<16xindex> -> vector<16xf32>
/// ```
///
/// Example 2 (lane level):
/// lane level only accepts the offsets variant. chunk_size can be inferred from result
/// type. In this example, chunk_size is 8.
/// ```mlir
///   %2 = xegpu.load %1[%2], %0 <{l1_hint = #xegpu.cache_hint<cached>,
///                            l2_hint = #xegpu.cache_hint<uncached>,
///                            l3_hint = #xegpu.cache_hint<uncached>}>
///         : memref<128xf32>, vector<1xindex>, vector<1xi1> -> vector<8xf32>
/// ```
#[mlir::op(
    "xegpu.load",
    verifier,
    format = "$source `[` $offsets `]` `,` $mask prop-dict attr-dict `:` qualified(type($source)) `,` qualified(type($offsets)) `,` qualified(type($mask)) `->` type($value)",
    results(value),
    effects(read(op)),
    ods(
        "chunk_size" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "l1_hint" = C::DialectCases(
            "xegpu.cache_hint",
            Pick::OneOf(&[
                "cached",
                "uncached",
                "streaming",
                "read_invalidate",
                "write_back",
                "write_through"
            ])
        ),
        "l2_hint" = C::DialectCases(
            "xegpu.cache_hint",
            Pick::OneOf(&[
                "cached",
                "uncached",
                "streaming",
                "read_invalidate",
                "write_back",
                "write_through"
            ])
        ),
        "l3_hint" = C::DialectCases(
            "xegpu.cache_hint",
            Pick::OneOf(&[
                "cached",
                "uncached",
                "streaming",
                "read_invalidate",
                "write_back",
                "write_through"
            ])
        ),
        "contiguity" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    types(
        "source" = Tp::Or(&[
            Tp::And(&[
                Tp::MemRef,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(1),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(4),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(8),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(16),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(32),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(64),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(1),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(8),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(16),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(32),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(64),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(1),
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        Some(8),
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        Some(16),
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        Some(32),
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        Some(64),
                        Some(Sign::Unsigned)
                    ),
                    Tp::Float(FloatKind::F4E2M1FN),
                    Tp::Float(FloatKind::F8E4M3FN),
                    Tp::Float(FloatKind::F8E5M2),
                    Tp::Float(FloatKind::F8E8M0FNU),
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64),
                    Tp::Float(FloatKind::BF16),
                    Tp::Float(FloatKind::TF32)
                ])),
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    1
                )
            ]),
            Tp::Int(
                Some(64),
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )
        ]),
        "offsets" = Tp::Or(&[
            Tp::And(&[
                Tp::FixedVector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Index)
            ]),
            Tp::Index
        ]),
        "mask" = Tp::Or(&[
            Tp::And(&[
                Tp::FixedVector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Int(
                    Some(1),
                    Some(Sign::Signless)
                ))
            ]),
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            )
        ]),
        "value" = Tp::Or(&[
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(1),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(4),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(8),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(16),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(32),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(64),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(1),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(8),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(16),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(32),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(64),
                        Some(Sign::Signed)
                    ),
                    Tp::Int(
                        Some(1),
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        Some(8),
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        Some(16),
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        Some(32),
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        Some(64),
                        Some(Sign::Unsigned)
                    ),
                    Tp::Float(FloatKind::F4E2M1FN),
                    Tp::Float(FloatKind::F8E4M3FN),
                    Tp::Float(FloatKind::F8E5M2),
                    Tp::Float(FloatKind::F8E8M0FNU),
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64),
                    Tp::Float(FloatKind::BF16),
                    Tp::Float(FloatKind::TF32)
                ])),
                Tp::Or(&[
                    Tp::Rank(
                        Cmp::Eq,
                        1
                    ),
                    Tp::Rank(
                        Cmp::Eq,
                        2
                    ),
                    Tp::Rank(
                        Cmp::Eq,
                        3
                    ),
                    Tp::Rank(
                        Cmp::Eq,
                        4
                    ),
                    Tp::Rank(
                        Cmp::Eq,
                        5
                    ),
                    Tp::Rank(
                        Cmp::Eq,
                        6
                    ),
                    Tp::Rank(
                        Cmp::Eq,
                        7
                    ),
                    Tp::Rank(
                        Cmp::Eq,
                        8
                    )
                ])
            ]),
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(4),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(8),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(16),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(1),
                Some(Sign::Signed)
            ),
            Tp::Int(
                Some(8),
                Some(Sign::Signed)
            ),
            Tp::Int(
                Some(16),
                Some(Sign::Signed)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Signed)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signed)
            ),
            Tp::Int(
                Some(1),
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                Some(8),
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                Some(16),
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Unsigned)
            ),
            Tp::Float(FloatKind::F4E2M1FN),
            Tp::Float(FloatKind::F8E4M3FN),
            Tp::Float(FloatKind::F8E5M2),
            Tp::Float(FloatKind::F8E8M0FNU),
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::Float(FloatKind::BF16),
            Tp::Float(FloatKind::TF32)
        ])
    )
)]
pub struct LoadGatherOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(offsets_ty)]
    pub offsets: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[attr(int = "i64")]
    pub chunk_size: Option<Attribute<'a>>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l1_hint: Option<Attribute<'a>>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l2_hint: Option<Attribute<'a>>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l3_hint: Option<Attribute<'a>>,
    pub layout: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub contiguity: Option<Attribute<'a>>,
    pub source_ty: Type<'a>,
    pub offsets_ty: Type<'a>,
    pub mask_ty: Type<'a>,
    pub value: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for LoadGatherOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::hints(ssa, op, false)?;
            super::Rules::gather(ssa, op, true)?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept load_accept_0 {
            input: r#"gpu.module @materializecast {
  gpu.func @materialize_ui64(%src: ui64) kernel {
    %offset = arith.constant 0 : index
    %mask = arith.constant 1 : i1
    %val = xegpu.load %src[%offset], %mask : ui64, index, i1 -> vector<1xf32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @materializecast {
    gpu.func @materialize_ui64(%arg0: ui64) kernel {
      %c0 = arith.constant 0 : index
      %true = arith.constant true
      %0 = xegpu.load %arg0[%c0], %true  : ui64, index, i1 -> vector<1xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "materializecast"}> ({
    "gpu.func"() <{function_type = (ui64) -> (), kernel}> ({
    ^bb0(%arg0: ui64):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "arith.constant"() <{value = true}> : () -> i1
      %2 = "xegpu.load"(%arg0, %0, %1) : (ui64, index, i1) -> vector<1xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "materialize_ui64"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_accept_1 {
            input: r#"gpu.module @materializecast {
  gpu.func @materialize_ui32(%src: ui32) kernel {
    %offset = arith.constant 0 : index
    %mask = arith.constant 1 : i1
    %val = xegpu.load %src[%offset], %mask : ui32, index, i1 -> vector<1xf32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @materializecast {
    gpu.func @materialize_ui32(%arg0: ui32) kernel {
      %c0 = arith.constant 0 : index
      %true = arith.constant true
      %0 = xegpu.load %arg0[%c0], %true  : ui32, index, i1 -> vector<1xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "materializecast"}> ({
    "gpu.func"() <{function_type = (ui32) -> (), kernel}> ({
    ^bb0(%arg0: ui32):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "arith.constant"() <{value = true}> : () -> i1
      %2 = "xegpu.load"(%arg0, %0, %1) : (ui32, index, i1) -> vector<1xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "materialize_ui32"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_accept_2 {
            input: r#"func.func @load_partial_mask(%ptr: i64, %mask: vector<32xi1>) -> vector<32xf32> {
  %offsets = vector.step : vector<32xindex>
  %v = xegpu.load %ptr[%offsets], %mask
      : i64, vector<32xindex>, vector<32xi1> -> vector<32xf32>
  return %v : vector<32xf32>
}
"#,
            custom: r#"module {
  func.func @load_partial_mask(%arg0: i64, %arg1: vector<32xi1>) -> vector<32xf32> {
    %0 = vector.step : vector<32xindex>
    %1 = xegpu.load %arg0[%0], %arg1  : i64, vector<32xindex>, vector<32xi1> -> vector<32xf32>
    return %1 : vector<32xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i64, vector<32xi1>) -> vector<32xf32>, sym_name = "load_partial_mask"}> ({
  ^bb0(%arg0: i64, %arg1: vector<32xi1>):
    %0 = "vector.step"() : () -> vector<32xindex>
    %1 = "xegpu.load"(%arg0, %0, %arg1) : (i64, vector<32xindex>, vector<32xi1>) -> vector<32xf32>
    "func.return"(%1) : (vector<32xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify load_reject_verify_3 {
            input: r#"func.func @contiguity_too_small(%src: i64, %offset: vector<16xindex>, %mask: vector<16xi1>) {
  %val = xegpu.load %src[%offset], %mask <{contiguity = 1 : i64}>
      : i64, vector<16xindex>, vector<16xi1> -> vector<16xf32>
  return
}
"#,
            error: r#"'xegpu.load' op contiguity = 1 (must be >= 2)"#,
        }
        reject_verify load_reject_verify_4 {
            input: r#"func.func @contiguity_does_not_divide(%src: i64, %offset: vector<6xindex>, %mask: vector<6xi1>) {
  %val = xegpu.load %src[%offset], %mask <{contiguity = 4 : i64}>
      : i64, vector<6xindex>, vector<6xi1> -> vector<6xf32>
  return
}
"#,
            error: r#"'xegpu.load' op contiguity = 4 (must divide the innermost offsets dim 6)"#,
        }
        accept load_cover_0 {
            input: r#"func.func @user_attr_preserved(%ptr: i64) -> vector<32xf32> {
  %offsets = vector.step : vector<32xindex>
  %mask = arith.constant dense<true> : vector<32xi1>
  %v = xegpu.load %ptr[%offsets], %mask <{contiguity = 2 : i64}>
      : i64, vector<32xindex>, vector<32xi1> -> vector<32xf32>
  return %v : vector<32xf32>
}
"#,
            custom: r#"module {
  func.func @user_attr_preserved(%arg0: i64) -> vector<32xf32> {
    %0 = vector.step : vector<32xindex>
    %cst = arith.constant dense<true> : vector<32xi1>
    %1 = xegpu.load %arg0[%0], %cst <{contiguity = 2 : i64}> : i64, vector<32xindex>, vector<32xi1> -> vector<32xf32>
    return %1 : vector<32xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i64) -> vector<32xf32>, sym_name = "user_attr_preserved"}> ({
  ^bb0(%arg0: i64):
    %0 = "vector.step"() : () -> vector<32xindex>
    %1 = "arith.constant"() <{value = dense<true> : vector<32xi1>}> : () -> vector<32xi1>
    %2 = "xegpu.load"(%arg0, %0, %1) <{contiguity = 2 : i64}> : (i64, vector<32xindex>, vector<32xi1>) -> vector<32xf32>
    "func.return"(%2) : (vector<32xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_cover_1 {
            input: r#"gpu.module @test {
gpu.func @load_gather_i64_src_value_offset(%src: i64, %offset: vector<1xindex>, %dst: memref<1xf16>, %mask: vector<1xi1>) {
  %0 = xegpu.load %src[%offset], %mask <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>}>
      : i64, vector<1xindex>, vector<1xi1> -> vector<1xf16>
  %c0 = arith.constant 0 : index
  vector.store %0, %dst[%c0] : memref<1xf16>, vector<1xf16>
  gpu.return
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    gpu.func @load_gather_i64_src_value_offset(%arg0: i64, %arg1: vector<1xindex>, %arg2: memref<1xf16>, %arg3: vector<1xi1>) {
      %0 = xegpu.load %arg0[%arg1], %arg3 <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>}> : i64, vector<1xindex>, vector<1xi1> -> vector<1xf16>
      %c0 = arith.constant 0 : index
      vector.store %0, %arg2[%c0] : memref<1xf16>, vector<1xf16>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "gpu.func"() <{function_type = (i64, vector<1xindex>, memref<1xf16>, vector<1xi1>) -> ()}> ({
    ^bb0(%arg0: i64, %arg1: vector<1xindex>, %arg2: memref<1xf16>, %arg3: vector<1xi1>):
      %0 = "xegpu.load"(%arg0, %arg1, %arg3) <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>}> : (i64, vector<1xindex>, vector<1xi1>) -> vector<1xf16>
      %1 = "arith.constant"() <{value = 0 : index}> : () -> index
      "vector.store"(%0, %arg2, %1) : (vector<1xf16>, memref<1xf16>, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "load_gather_i64_src_value_offset"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_cover_2 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "materializecast"}> ({
    "gpu.func"() <{function_type = (ui64) -> (), kernel}> ({
    ^bb0(%arg0: ui64):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "arith.constant"() <{value = true}> : () -> i1
      %2 = "xegpu.load"(%arg0, %0, %1) <{l3_hint = #xegpu.cache_hint<cached>}> : (ui64, index, i1) -> vector<1xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "materialize_ui64"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  gpu.module @materializecast {
    gpu.func @materialize_ui64(%arg0: ui64) kernel {
      %c0 = arith.constant 0 : index
      %true = arith.constant true
      %0 = xegpu.load %arg0[%c0], %true <{l3_hint = #xegpu.cache_hint<cached>}> : ui64, index, i1 -> vector<1xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "materializecast"}> ({
    "gpu.func"() <{function_type = (ui64) -> (), kernel}> ({
    ^bb0(%arg0: ui64):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "arith.constant"() <{value = true}> : () -> i1
      %2 = "xegpu.load"(%arg0, %0, %1) <{l3_hint = #xegpu.cache_hint<cached>}> : (ui64, index, i1) -> vector<1xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "materialize_ui64"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_cover_3 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (i64, vector<32xi1>) -> vector<32xf32>, sym_name = "load_partial_mask"}> ({
  ^bb0(%arg0: i64, %arg1: vector<32xi1>):
    %0 = "vector.step"() : () -> vector<32xindex>
    %1 = "xegpu.load"(%arg0, %0, %arg1) <{chunk_size = 0 : i64}> : (i64, vector<32xindex>, vector<32xi1>) -> vector<32xf32>
    "func.return"(%1) : (vector<32xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @load_partial_mask(%arg0: i64, %arg1: vector<32xi1>) -> vector<32xf32> {
    %0 = vector.step : vector<32xindex>
    %1 = xegpu.load %arg0[%0], %arg1 <{chunk_size = 0 : i64}> : i64, vector<32xindex>, vector<32xi1> -> vector<32xf32>
    return %1 : vector<32xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i64, vector<32xi1>) -> vector<32xf32>, sym_name = "load_partial_mask"}> ({
  ^bb0(%arg0: i64, %arg1: vector<32xi1>):
    %0 = "vector.step"() : () -> vector<32xindex>
    %1 = "xegpu.load"(%arg0, %0, %arg1) <{chunk_size = 0 : i64}> : (i64, vector<32xindex>, vector<32xi1>) -> vector<32xf32>
    "func.return"(%1) : (vector<32xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_cover_4 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "materializecast"}> ({
    "gpu.func"() <{function_type = (ui64) -> (), kernel}> ({
    ^bb0(%arg0: ui64):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "arith.constant"() <{value = true}> : () -> i1
      %2 = "xegpu.load"(%arg0, %0, %1) <{layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>}> : (ui64, index, i1) -> vector<1xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "materialize_ui64"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  gpu.module @materializecast {
    gpu.func @materialize_ui64(%arg0: ui64) kernel {
      %c0 = arith.constant 0 : index
      %true = arith.constant true
      %0 = xegpu.load %arg0[%c0], %true <{layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>}> : ui64, index, i1 -> vector<1xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "materializecast"}> ({
    "gpu.func"() <{function_type = (ui64) -> (), kernel}> ({
    ^bb0(%arg0: ui64):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "arith.constant"() <{value = true}> : () -> i1
      %2 = "xegpu.load"(%arg0, %0, %1) <{layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>}> : (ui64, index, i1) -> vector<1xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "materialize_ui64"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
