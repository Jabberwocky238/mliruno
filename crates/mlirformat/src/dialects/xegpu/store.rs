#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.store`: store data to scattered memory locations.
///
/// It (aka. store) stores data to scattered memory locations. The value is
/// typically a 1D vector. But when the chunk size of the TensorDesc is larger than 1, it will be
/// a 2D vector instead. For the later case, dim-1 of the value correspods to the simd lanes
/// and the dim-0 of the value corresponds to the chunk size stored per lane. So `store_scatter`
/// has transpose effect, which is similar to `load_gather`. Therefore, a transpose attribute is
/// introduced on purpose, making sure users are aware of this implicit transformation.
///
/// In lane level, the result is a 1D vector that represents the data to be stored by
/// each lane. If size is not 1, size should be equal to the chunk size.
///
/// This operation serves as an anchor through which users assign a layout attribute
/// to govern computation distribution.
///
///   Arguments:
///
///   - `value`: represents the data to be stored.
///
///   - `dest`: represents the memory region to be stored to, which can be either a
///       1D memref or pointer (ui64, ui32, i64 or i32).
///
///   - `offsets`: represents offsets from dest.
///       offsets is a vector of `index` type and vector length is either the subgroup size
///       or 1 at lane level. scalar offset is also valid for lane level.
///
///   - `mask`: is a vector of `i1` type, which is used to mask out the memory access.
///       mask is a vector of size equal to the subgroup size, or 1 at lane level.
///       scalar mask is also valid for lane level.
///
///   - `chunk_size`: [optional] represents contiguous number of elements to store to per work item.
///
///   - `l1_hint`, `l2_hint`, `l3_hint`: [optional] cache hints for each level of cache.
///
///   - `layout`: [optional] Describes the expected layout of the `tensor_desc` operand or the value
///     to be stored. Only valid at workgroup and subgroup levels.
///
///
/// Example 1 (Subgroup level):
/// A variant accepts memref as base pointer and an offset.
/// The dest operand could be a raw pointer (uint64_t).
/// ```mlir
///   %a = memref.alloc() : memref<1024xf32>
///   %val = arith.constant dense<0.0> : vector<16xf32>
///   %offsets = vector.step : vector<16xindex>
///   %mask = vector.constant_mask [16]: vector<16xi1>
///   xegpu.store %val, %a[%offsets], %mask {l1_hint = #xegpu.cache_hint<cached>,
///                          l2_hint = #xegpu.cache_hint<cached>,
///                          l3_hint = #xegpu.cache_hint<cached>,
///                          layout = #xegpu.layout<lane_layout = [16], lane_data = [1]>}
///     : vector<16xf32>, memref<1024xf32>, vector<16xi1>, vector<16xindex>
/// ```
///
/// Example 2 (Lane level):
/// Lane level IR only accepts the offsets variant. chunk_size can be inferred from value
/// type. In this example, chunk_size is 8.
/// ```mlir
///   xegpu.store %0, %1[%2], %3 <{l1_hint = #xegpu.cache_hint<uncached>,
///                            l2_hint = #xegpu.cache_hint<write_back>,
///                            l3_hint = #xegpu.cache_hint<write_through>}>
///         : vector<8xf32>, memref<256xf32>, vector<1xindex>, vector<1xi1>
/// ```
#[mlir::op(
    "xegpu.store",
    verifier,
    format = "$value `,` $dest `[` $offsets `]` `,` $mask prop-dict attr-dict `:` qualified(type($value)) `,` qualified(type($dest)) `,` qualified(type($offsets)) `,` qualified(type($mask))",
    effects(write(op)),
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
        ]),
        "dest" = Tp::Or(&[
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
        ])
    )
)]
pub struct StoreScatterOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(dest_ty)]
    pub dest: ValueId,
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
    pub value_ty: Type<'a>,
    pub dest_ty: Type<'a>,
    pub offsets_ty: Type<'a>,
    pub mask_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for StoreScatterOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::hints(ssa, op, true)?;
            super::Rules::gather(ssa, op, false)?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept store_accept_0 {
            input: r#"func.func @store_step_offsets(%ptr: i64, %v: vector<32xf32>) {
  %offsets = vector.step : vector<32xindex>
  %mask = arith.constant dense<true> : vector<32xi1>
  xegpu.store %v, %ptr[%offsets], %mask
      : vector<32xf32>, i64, vector<32xindex>, vector<32xi1>
  return
}
"#,
            custom: r#"module {
  func.func @store_step_offsets(%arg0: i64, %arg1: vector<32xf32>) {
    %0 = vector.step : vector<32xindex>
    %cst = arith.constant dense<true> : vector<32xi1>
    xegpu.store %arg1, %arg0[%0], %cst  : vector<32xf32>, i64, vector<32xindex>, vector<32xi1>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i64, vector<32xf32>) -> (), sym_name = "store_step_offsets"}> ({
  ^bb0(%arg0: i64, %arg1: vector<32xf32>):
    %0 = "vector.step"() : () -> vector<32xindex>
    %1 = "arith.constant"() <{value = dense<true> : vector<32xi1>}> : () -> vector<32xi1>
    "xegpu.store"(%arg1, %arg0, %0, %1) : (vector<32xf32>, i64, vector<32xindex>, vector<32xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_accept_1 {
            input: r#"gpu.module @kernel_store [#xevm.target<chip = "pvc">] {
  gpu.func @store_step(%ptr: i64, %v: vector<32xf32>) {
    %offsets = vector.step : vector<32xindex>
    %mask = arith.constant dense<true> : vector<32xi1>
    xegpu.store %v, %ptr[%offsets], %mask
        : vector<32xf32>, i64, vector<32xindex>, vector<32xi1>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @kernel_store [#xevm.target<chip = "pvc">] {
    gpu.func @store_step(%arg0: i64, %arg1: vector<32xf32>) {
      %0 = vector.step : vector<32xindex>
      %cst = arith.constant dense<true> : vector<32xi1>
      xegpu.store %arg1, %arg0[%0], %cst  : vector<32xf32>, i64, vector<32xindex>, vector<32xi1>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernel_store", targets = [#xevm.target<chip = "pvc">]}> ({
    "gpu.func"() <{function_type = (i64, vector<32xf32>) -> ()}> ({
    ^bb0(%arg0: i64, %arg1: vector<32xf32>):
      %0 = "vector.step"() : () -> vector<32xindex>
      %1 = "arith.constant"() <{value = dense<true> : vector<32xi1>}> : () -> vector<32xi1>
      "xegpu.store"(%arg1, %arg0, %0, %1) : (vector<32xf32>, i64, vector<32xindex>, vector<32xi1>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "store_step"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_accept_2 {
            input: r#"gpu.module @test {
gpu.func @store_scatter_i64_src_value_offset(%src: i64, %offset: vector<1xindex>, %mask: vector<1xi1>) {
  %0 = arith.constant dense<2.9>: vector<1xf32>
  xegpu.store %0, %src[%offset], %mask <{l1_hint = #xegpu.cache_hint<write_back>, l2_hint = #xegpu.cache_hint<uncached>}>
      : vector<1xf32>, i64, vector<1xindex>, vector<1xi1>
  gpu.return
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    gpu.func @store_scatter_i64_src_value_offset(%arg0: i64, %arg1: vector<1xindex>, %arg2: vector<1xi1>) {
      %cst = arith.constant dense<2.900000e+00> : vector<1xf32>
      xegpu.store %cst, %arg0[%arg1], %arg2 <{l1_hint = #xegpu.cache_hint<write_back>, l2_hint = #xegpu.cache_hint<uncached>}> : vector<1xf32>, i64, vector<1xindex>, vector<1xi1>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "gpu.func"() <{function_type = (i64, vector<1xindex>, vector<1xi1>) -> ()}> ({
    ^bb0(%arg0: i64, %arg1: vector<1xindex>, %arg2: vector<1xi1>):
      %0 = "arith.constant"() <{value = dense<2.900000e+00> : vector<1xf32>}> : () -> vector<1xf32>
      "xegpu.store"(%0, %arg0, %arg1, %arg2) <{l1_hint = #xegpu.cache_hint<write_back>, l2_hint = #xegpu.cache_hint<uncached>}> : (vector<1xf32>, i64, vector<1xindex>, vector<1xi1>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "store_scatter_i64_src_value_offset"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify store_reject_verify_3 {
            input: r#"func.func @store_scatter_offset_wi_1(%src: memref<?xf16>) {
  %val = arith.constant dense<2.9>: vector<4xf16>
  %offsets = arith.constant dense<[0]> : vector<1xindex>
  %mask = arith.constant dense<1>: vector<1xi1>
  xegpu.store %val, %src[%offsets], %mask
        : vector<4xf16>, memref<?xf16>, vector<1xindex>, vector<1xi1>
  return
}
"#,
            error: r#"'xegpu.store' op Mask should match value except the chunk size dim."#,
        }
        reject_verify store_reject_verify_4 {
            input: r#"func.func @store_scatter_simt_1(%dst: memref<?xf32>) {
  %0 = arith.constant dense<[0, 8, 16, 24]> : vector<4xindex>
  %1 = arith.constant dense<1>: vector<4xi1>
  %2 = arith.constant dense<2.9>: vector<6xf32>
  xegpu.store %2, %dst[%0], %1 <{chunk_size = 2}>
      : vector<6xf32>, memref<?xf32>, vector<4xindex>, vector<4xi1>
  return
}
"#,
            error: r#"'xegpu.store' op value elements must match chunk size 2"#,
        }
        accept store_cover_0 {
            input: r#"gpu.module @test {
func.func @scatter_ops_coalesce_chunksize(%src: memref<512xf32>) {
  %1 = arith.constant dense<1>: vector<16x32xi1>
  %offset = arith.constant dense<12> : vector<16x32xindex>
  %3 = xegpu.load %src[%offset], %1
      : memref<512xf32>, vector<16x32xindex>, vector<16x32xi1> -> vector<16x32xf32>
  xegpu.store %3, %src[%offset], %1 <{layout = #xegpu.layout<inst_data = [16, 16]>}>
      : vector<16x32xf32>, memref<512xf32>, vector<16x32xindex>, vector<16x32xi1>
  return
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    func.func @scatter_ops_coalesce_chunksize(%arg0: memref<512xf32>) {
      %cst = arith.constant dense<true> : vector<16x32xi1>
      %cst_0 = arith.constant dense<12> : vector<16x32xindex>
      %0 = xegpu.load %arg0[%cst_0], %cst  : memref<512xf32>, vector<16x32xindex>, vector<16x32xi1> -> vector<16x32xf32>
      xegpu.store %0, %arg0[%cst_0], %cst <{layout = #xegpu.layout<inst_data = [16, 16]>}> : vector<16x32xf32>, memref<512xf32>, vector<16x32xindex>, vector<16x32xi1>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (memref<512xf32>) -> (), sym_name = "scatter_ops_coalesce_chunksize"}> ({
    ^bb0(%arg0: memref<512xf32>):
      %0 = "arith.constant"() <{value = dense<true> : vector<16x32xi1>}> : () -> vector<16x32xi1>
      %1 = "arith.constant"() <{value = dense<12> : vector<16x32xindex>}> : () -> vector<16x32xindex>
      %2 = "xegpu.load"(%arg0, %1, %0) : (memref<512xf32>, vector<16x32xindex>, vector<16x32xi1>) -> vector<16x32xf32>
      "xegpu.store"(%2, %arg0, %1, %0) <{layout = #xegpu.layout<inst_data = [16, 16]>}> : (vector<16x32xf32>, memref<512xf32>, vector<16x32xindex>, vector<16x32xi1>) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_cover_1 {
            input: r#"gpu.module @test {
  // Self-derived sg layout: 256 threads / 16 = 16 subgroups, sg_data = 16.
  gpu.func @store_scatter(%dest: memref<256xf16>) kernel attributes {known_block_size = array<i32: 256, 1, 1>} {
    %val = arith.constant dense<25.5> : vector<256xf16>
    %offset = arith.constant dense<0> : vector<256xindex>
    %mask = arith.constant dense<1> : vector<256xi1>
    xegpu.store %val, %dest[%offset], %mask {chunk_size = 1, l1_hint = #xegpu.cache_hint<cached>}
      : vector<256xf16>, memref<256xf16>, vector<256xindex>, vector<256xi1>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @test {
    gpu.func @store_scatter(%arg0: memref<256xf16>) kernel attributes {known_block_size = array<i32: 256, 1, 1>} {
      %cst = arith.constant dense<2.550000e+01> : vector<256xf16>
      %cst_0 = arith.constant dense<0> : vector<256xindex>
      %cst_1 = arith.constant dense<true> : vector<256xi1>
      xegpu.store %cst, %arg0[%cst_0], %cst_1 <{chunk_size = 1 : i64, l1_hint = #xegpu.cache_hint<cached>}> : vector<256xf16>, memref<256xf16>, vector<256xindex>, vector<256xi1>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "gpu.func"() <{function_type = (memref<256xf16>) -> (), kernel, known_block_size = array<i32: 256, 1, 1>}> ({
    ^bb0(%arg0: memref<256xf16>):
      %0 = "arith.constant"() <{value = dense<2.550000e+01> : vector<256xf16>}> : () -> vector<256xf16>
      %1 = "arith.constant"() <{value = dense<0> : vector<256xindex>}> : () -> vector<256xindex>
      %2 = "arith.constant"() <{value = dense<true> : vector<256xi1>}> : () -> vector<256xi1>
      "xegpu.store"(%0, %arg0, %1, %2) <{chunk_size = 1 : i64, l1_hint = #xegpu.cache_hint<cached>}> : (vector<256xf16>, memref<256xf16>, vector<256xindex>, vector<256xi1>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "store_scatter"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (i64, vector<32xf32>) -> (), sym_name = "store_step_offsets"}> ({
  ^bb0(%arg0: i64, %arg1: vector<32xf32>):
    %0 = "vector.step"() : () -> vector<32xindex>
    %1 = "arith.constant"() <{value = dense<true> : vector<32xi1>}> : () -> vector<32xi1>
    "xegpu.store"(%arg1, %arg0, %0, %1) <{l3_hint = #xegpu.cache_hint<cached>}> : (vector<32xf32>, i64, vector<32xindex>, vector<32xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @store_step_offsets(%arg0: i64, %arg1: vector<32xf32>) {
    %0 = vector.step : vector<32xindex>
    %cst = arith.constant dense<true> : vector<32xi1>
    xegpu.store %arg1, %arg0[%0], %cst <{l3_hint = #xegpu.cache_hint<cached>}> : vector<32xf32>, i64, vector<32xindex>, vector<32xi1>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i64, vector<32xf32>) -> (), sym_name = "store_step_offsets"}> ({
  ^bb0(%arg0: i64, %arg1: vector<32xf32>):
    %0 = "vector.step"() : () -> vector<32xindex>
    %1 = "arith.constant"() <{value = dense<true> : vector<32xi1>}> : () -> vector<32xi1>
    "xegpu.store"(%arg1, %arg0, %0, %1) <{l3_hint = #xegpu.cache_hint<cached>}> : (vector<32xf32>, i64, vector<32xindex>, vector<32xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_cover_3 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (i64, vector<32xf32>) -> (), sym_name = "store_step_offsets"}> ({
  ^bb0(%arg0: i64, %arg1: vector<32xf32>):
    %0 = "vector.step"() : () -> vector<32xindex>
    %1 = "arith.constant"() <{value = dense<true> : vector<32xi1>}> : () -> vector<32xi1>
    "xegpu.store"(%arg1, %arg0, %0, %1) <{contiguity = 32 : i64}> : (vector<32xf32>, i64, vector<32xindex>, vector<32xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @store_step_offsets(%arg0: i64, %arg1: vector<32xf32>) {
    %0 = vector.step : vector<32xindex>
    %cst = arith.constant dense<true> : vector<32xi1>
    xegpu.store %arg1, %arg0[%0], %cst <{contiguity = 32 : i64}> : vector<32xf32>, i64, vector<32xindex>, vector<32xi1>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i64, vector<32xf32>) -> (), sym_name = "store_step_offsets"}> ({
  ^bb0(%arg0: i64, %arg1: vector<32xf32>):
    %0 = "vector.step"() : () -> vector<32xindex>
    %1 = "arith.constant"() <{value = dense<true> : vector<32xi1>}> : () -> vector<32xi1>
    "xegpu.store"(%arg1, %arg0, %0, %1) <{contiguity = 32 : i64}> : (vector<32xf32>, i64, vector<32xindex>, vector<32xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
