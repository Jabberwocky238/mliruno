#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.prefetch`: prefetches a set of scattered data points to cache
///
/// It issues instructions to prefetch a set of scattered data points
/// from memory to each level of the cache based on their cache policy.
/// As compared to prefetch_nd, which works on non-scattered TensorDesc,
/// it works on scattered TensorDesc instead.
///
/// This operation serves as an anchor through which users assign a layout attribute
/// to govern computation distribution.
///
/// Arguments:
///
/// - `source`: represents the memory region to be loaded from, which can be either a
///     1D memref or pointer (ui64, ui32, i64 or i32).
///
/// - `offsets`: represents offsets from source.
///     offsets is a vector of `index` type and vector length is either the subgroup size
///     or 1 at lane level. scalar offset is also valid for lane level.
///
/// - `l1_hint`, `l2_hint`, `l3_hint`: [optional] cache hints for each level of cache.
///
/// - `offset_align_byte`: [optional] required if `source` is a pointer. If `source` is not a pointer,
///     it is not allowed. Represents the alignment in bytes of each offset in offsets.
///
/// - `layout`: [optional] Describes the expected layout of the `tensor_desc` or `offsets`
///   operand. Only valid at workgroup and subgroup levels.
///
/// Example 1 (Workgroup level):
/// ```mlir
///   %a = memref.alloc() : memref<256xf16>
///   %offsets = arith.constant dense<[0, 1, ..., 255]> : vector<256xindex>
///   xegpu.prefetch %a[%offsets] {l1_hint = #xegpu.cache_hint<cached>,
///                          l2_hint = #xegpu.cache_hint<cached>,
///                          l3_hint = #xegpu.cache_hint<cached>,
///                          layout = #xegpu.layout<sg_layout = [8], sg_data = [32]>
///                          }
///     : memref<256xf16>, vector<256xindex>
/// ```
///
/// Example 2 (lane level):
/// A variant accepts memref or integer (raw pointer) as base and offsets directly.
/// The source operand could be a raw pointer (ui64, ui32, i64, i32).
/// ```mlir
///   %a = memref.alloc() : memref<1024xf32>
///   %0 = arith.constant dense<[0, 16, 32, 64]> : vector<4xindex>
///   xegpu.prefetch %a[%0] {l1_hint = #xegpu.cache_hint<cached>,
///                          l2_hint = #xegpu.cache_hint<cached>,
///                          l3_hint = #xegpu.cache_hint<cached>}
///     : memref<1024xf32>, vector<4xindex>
/// ```
///
/// Example 3 (lane level):
/// lane level only accepts the offsets variant.
/// ```mlir
///   xegpu.prefetch %0[%1] {l1_hint = #xegpu.cache_hint<cached>,
///                          l2_hint = #xegpu.cache_hint<cached>,
///                          l3_hint = #xegpu.cache_hint<cached>}
///     : memref<256xf32>, vector<1xindex>
/// ```
///
/// Example 4 (lane level):
/// lane level only accepts the offsets variant.
/// ```mlir
///   xegpu.prefetch %0[%1] {l1_hint = #xegpu.cache_hint<cached>,
///                          l2_hint = #xegpu.cache_hint<cached>,
///                          l3_hint = #xegpu.cache_hint<cached>,
///                          offset_align_byte = 2}
///     : i64, vector<1xindex>
/// ```
#[mlir::op(
    "xegpu.prefetch",
    verifier,
    format = "$source `[` $offsets `]` prop-dict attr-dict `:` qualified(type($source)) `,` qualified(type($offsets))",
    ods(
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
        "offset_align_byte" = C::Int {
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
        ])
    )
)]
pub struct PrefetchOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(offsets_ty)]
    pub offsets: ValueId,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l1_hint: Option<Attribute<'a>>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l2_hint: Option<Attribute<'a>>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l3_hint: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub offset_align_byte: Option<Attribute<'a>>,
    pub layout: Option<Attribute<'a>>,
    pub source_ty: Type<'a>,
    pub offsets_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for PrefetchOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::hints(ssa, op, false)?;
            let int = ssa.operands(op).first().is_some_and(|v| matches!(ssa.value_type(*v), crate::Type::Integer { .. }));
            let align = ssa.op(op).prop("offset_align_byte").is_some();
            if int && !align {
                return Err("offset_align_byte is required with integer source.".into());
            }
            if align && !int {
                return Err("offset_align_byte only allowed with integer source.".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept prefetch_accept_0 {
            input: r#"gpu.module @test {
gpu.func @prefetch_i64_src_value_offset(%src: i64, %offset: vector<1xindex>) {
  xegpu.prefetch %src[%offset] <{offset_align_byte=4, l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>}>
      : i64, vector<1xindex>
  gpu.return
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    gpu.func @prefetch_i64_src_value_offset(%arg0: i64, %arg1: vector<1xindex>) {
      xegpu.prefetch %arg0[%arg1] <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>, offset_align_byte = 4 : i64}> : i64, vector<1xindex>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "gpu.func"() <{function_type = (i64, vector<1xindex>) -> ()}> ({
    ^bb0(%arg0: i64, %arg1: vector<1xindex>):
      "xegpu.prefetch"(%arg0, %arg1) <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>, offset_align_byte = 4 : i64}> : (i64, vector<1xindex>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "prefetch_i64_src_value_offset"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept prefetch_accept_1 {
            input: r#"gpu.module @test {
gpu.func @prefetch_memref_src_value_offset(%src: memref<256xf32>, %offset: vector<1xindex>) {
  xegpu.prefetch %src[%offset] <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>}>
      : memref<256xf32>, vector<1xindex>
  gpu.return
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    gpu.func @prefetch_memref_src_value_offset(%arg0: memref<256xf32>, %arg1: vector<1xindex>) {
      xegpu.prefetch %arg0[%arg1] <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>}> : memref<256xf32>, vector<1xindex>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "gpu.func"() <{function_type = (memref<256xf32>, vector<1xindex>) -> ()}> ({
    ^bb0(%arg0: memref<256xf32>, %arg1: vector<1xindex>):
      "xegpu.prefetch"(%arg0, %arg1) <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>}> : (memref<256xf32>, vector<1xindex>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "prefetch_memref_src_value_offset"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept prefetch_accept_2 {
            input: r#"gpu.module @test {
func.func @prefetch_1d(%arg0: memref<256xf16>){
  %offset = vector.step : vector<16xindex>
  xegpu.prefetch %arg0[%offset] <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>, layout = #xegpu.layout<lane_layout = [16], lane_data = [1]>}> : memref<256xf16>, vector<16xindex>
  return
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    func.func @prefetch_1d(%arg0: memref<256xf16>) {
      %0 = vector.step : vector<16xindex>
      xegpu.prefetch %arg0[%0] <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>, layout = #xegpu.layout<lane_layout = [16], lane_data = [1]>}> : memref<256xf16>, vector<16xindex>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (memref<256xf16>) -> (), sym_name = "prefetch_1d"}> ({
    ^bb0(%arg0: memref<256xf16>):
      %0 = "vector.step"() : () -> vector<16xindex>
      "xegpu.prefetch"(%arg0, %0) <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>, layout = #xegpu.layout<lane_layout = [16], lane_data = [1]>}> : (memref<256xf16>, vector<16xindex>) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify prefetch_reject_verify_3 {
            input: r#"func.func @prefetch_offset_wi_5(%src: i64) {
  %offsets = arith.constant dense<[0]> : vector<1xindex>
  xegpu.prefetch %src[%offsets] : i64, vector<1xindex>
  return
}
"#,
            error: r#"'xegpu.prefetch' op offset_align_byte is required with integer source."#,
        }
        reject_verify prefetch_reject_verify_4 {
            input: r#"func.func @prefetch_offset_wi_1(%src: memref<4x4xf32>) {
  %offsets = arith.constant dense<[0]> : vector<1xindex>
  xegpu.prefetch %src[%offsets]: memref<4x4xf32>, vector<1xindex>
  return
}
"#,
            error: r#"'xegpu.prefetch' op operand #0 must be 1D memref of 1-bit signless integer or 4-bit signless integer or 8-bit signless integer or 16-bit signless integer or 32-bit signless integer or 64-bit signless integer or 1-bit signed integer or 8-bit signed integer or 16-bit signed integer or 32-bit signed integer or 64-bit signed integer or 1-bit unsigned integer or 8-bit unsigned integer or 16-bit unsigned integer or 32-bit unsigned integer or 64-bit unsigned integer or f4E2M1FN type or f8E4M3FN type or f8E5M2 type or f8E8M0FNU type or 16-bit float or 32-bit float or 64-bit float or bfloat16 type or tf32 type values or 64-bit unsigned integer or 32-bit unsigned integer or 64-bit signless integer or 32-bit signless integer, but got 'memref<4x4xf32>'"#,
        }
        accept prefetch_cover_0 {
            input: r#"  %a = memref.alloc() : memref<1024xf32>
  %0 = arith.constant dense<[0, 16, 32, 64]> : vector<4xindex>
  xegpu.prefetch %a[%0] {l1_hint = #xegpu.cache_hint<cached>,
                         l2_hint = #xegpu.cache_hint<cached>,
                         l3_hint = #xegpu.cache_hint<cached>}
    : memref<1024xf32>, vector<4xindex>
"#,
            custom: r#"module {
  %alloc = memref.alloc() : memref<1024xf32>
  %cst = arith.constant dense<[0, 16, 32, 64]> : vector<4xindex>
  xegpu.prefetch %alloc[%cst] <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<cached>, l3_hint = #xegpu.cache_hint<cached>}> : memref<1024xf32>, vector<4xindex>
}

"#,
            generic: r#""builtin.module"() ({
  %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1024xf32>
  %1 = "arith.constant"() <{value = dense<[0, 16, 32, 64]> : vector<4xindex>}> : () -> vector<4xindex>
  "xegpu.prefetch"(%0, %1) <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<cached>, l3_hint = #xegpu.cache_hint<cached>}> : (memref<1024xf32>, vector<4xindex>) -> ()
}) : () -> ()

"#,
        }
        accept prefetch_cover_1 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "gpu.func"() <{function_type = (i64, vector<1xindex>) -> ()}> ({
    ^bb0(%arg0: i64, %arg1: vector<1xindex>):
      "xegpu.prefetch"(%arg0, %arg1) <{l2_hint = #xegpu.cache_hint<uncached>, offset_align_byte = 4 : i64}> : (i64, vector<1xindex>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "prefetch_i64_src_value_offset"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  gpu.module @test {
    gpu.func @prefetch_i64_src_value_offset(%arg0: i64, %arg1: vector<1xindex>) {
      xegpu.prefetch %arg0[%arg1] <{l2_hint = #xegpu.cache_hint<uncached>, offset_align_byte = 4 : i64}> : i64, vector<1xindex>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "gpu.func"() <{function_type = (i64, vector<1xindex>) -> ()}> ({
    ^bb0(%arg0: i64, %arg1: vector<1xindex>):
      "xegpu.prefetch"(%arg0, %arg1) <{l2_hint = #xegpu.cache_hint<uncached>, offset_align_byte = 4 : i64}> : (i64, vector<1xindex>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "prefetch_i64_src_value_offset"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept prefetch_cover_2 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "gpu.func"() <{function_type = (i64, vector<1xindex>) -> ()}> ({
    ^bb0(%arg0: i64, %arg1: vector<1xindex>):
      "xegpu.prefetch"(%arg0, %arg1) <{l1_hint = #xegpu.cache_hint<cached>, offset_align_byte = 4 : i64}> : (i64, vector<1xindex>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "prefetch_i64_src_value_offset"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  gpu.module @test {
    gpu.func @prefetch_i64_src_value_offset(%arg0: i64, %arg1: vector<1xindex>) {
      xegpu.prefetch %arg0[%arg1] <{l1_hint = #xegpu.cache_hint<cached>, offset_align_byte = 4 : i64}> : i64, vector<1xindex>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "gpu.func"() <{function_type = (i64, vector<1xindex>) -> ()}> ({
    ^bb0(%arg0: i64, %arg1: vector<1xindex>):
      "xegpu.prefetch"(%arg0, %arg1) <{l1_hint = #xegpu.cache_hint<cached>, offset_align_byte = 4 : i64}> : (i64, vector<1xindex>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "prefetch_i64_src_value_offset"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
