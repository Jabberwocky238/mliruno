#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.load_nd`: loads a n-D block from memory (represented by TensorDesc)to registers (represented by vector)
///
/// LoadNdOp essentially mimics the hardware block read instruction to read
/// a block of data from memory to register. It takes a set of optional cache
/// hints for each level of cache, L1, L2 and L3. If hardware does not have a
/// correspoding cache, Corresponding cache hint attribute will be masked.
///
/// The tensor descriptor can be 1D, 2D, 3D, or higher dimensional. When the
/// tensor descriptor has more than 2 dimensions, the leading dimensions are
/// treated as **batch dimensions** that are unrolled to unit dimensions during
/// lowering. At the subgroup level, the load_nd operation executes at 2D
/// granularity to match the 2D block IO hardware support. The result vector
/// has the same shape as the tensor descriptor. The number of offset indices
/// must match the rank of the tensor descriptor.
///
/// On Intel GPUs, hardware-supported packing rearranges data elements during
/// the load of the B operand when the element bit-width is less than 32 bits
/// (for example, fp16). The transpose feature reorders data during the load
/// when the element type is fp32 or fp64. These two features are mutually
/// exclusive and shall not be enabled simultaneously. Both features support only
/// 2D blocked tensor_desc.
///
/// At lane level, result vector represents the data to be loaded by each lane.
///
/// This operation serves as an anchor through which users assign a layout attribute
/// to govern computation distribution.
///
/// Arguments:
///
/// - `TensorDesc`: A tensor descriptor specifying the base nd-region of memory
///   and the tensor tile to be loaded. Can be 1D, 2D, 3D, or higher dimensional
///   where leading dimensions are batch dimensions.
///
/// - `offsets`: Index values representing per-dimension offsets from the base position
///   encoded in `TensorDesc`. They are encoded via `offsets` and `const_offsets`.
///   The number of offsets must match the tensor descriptor rank.
///
/// - `packed`: [optional] A unit attribute indicating that packing is applied
///   during the load when supported by the hardware. Only valid at lane level.
///
/// - `transpose`: [optional] An attribute describing a hardware-supported transpose
///   to be applied during the load. Only valid at Lane level.
///
/// - `l1_hint`, `l2_hint`, `l3_hint`: [optional] Cache-hint attributes indicating the
///   desired behavior at the L1, L2, and L3 cache levels.
///
/// - `layout`: [optional] Describes the expected layout of the `tensor_desc` operand as well as the result of the load (they are identical). Only valid at workgroup and subgroup levels.
///
/// Example 1 (Workgroup level, 2D):
/// ```mlir
///   xegpu.load_nd %1 {transpose = [1, 0],
///                     l1_hint = #xegpu.cache_hint<cached>,
///                     l2_hint = #xegpu.cache_hint<uncached>,
///                     l3_hint = #xegpu.cache_hint<streaming>,
///                     layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32]>}
///           : !xegpu.tensor_desc<32x256xf32> -> vector<32x256xf32>
/// ```
///
/// Example 2 (lane level, 2D):
/// ```mlir
///   xegpu.load_nd %1 {l1_hint = #xegpu.cache_hint<cached>,
///                     l2_hint = #xegpu.cache_hint<uncached>}>
///     : !xegpu.tensor_desc<8x16xf32> -> vector<8xf32>
/// ```
///
/// Example 3 (3D with batch dimension):
/// ```mlir
///   // Load 4 independent 8x16 blocks
///   %result = xegpu.load_nd %tdesc[0, 0, 0] <{l1_hint = #xegpu.cache_hint<cached>}>
///     : !xegpu.tensor_desc<4x8x16xf16> -> vector<4x8x16xf16>
/// ```
#[mlir::op(
    "xegpu.load_nd",
    verifier,
    format = "$TensorDesc `` custom<DynamicIndexList>($offsets, $const_offsets) prop-dict attr-dict `:` qualified(type($TensorDesc)) `->` type($value)",
    results(value),
    effects(read(op)),
    ods(
        "const_offsets" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "packed" = C::Unit,
        "transpose" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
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
        )
    ),
    kinds(results = [K::Vector]),
    types(
        "TensorDesc" = Tp::Dialect("xegpu.tensor_desc"),
        "offsets" = Tp::Index,
        "value" = Tp::And(&[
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
        ])
    ),
    matches("all of {value, TensorDesc} have same element type" = Same(
        What::Elem,
        &[
            "value",
            "TensorDesc"
        ]
    ))
)]
pub struct LoadNdOp<'a> {
    #[slot(tensor_desc_ty, name = "TensorDesc")]
    pub tensor_desc: ValueId,
    #[slot(offsets_ty)]
    pub offsets: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub const_offsets: Attribute<'a>,
    pub packed: bool,
    #[attr(dense = "i64")]
    pub transpose: Option<Attribute<'a>>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l1_hint: Option<Attribute<'a>>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l2_hint: Option<Attribute<'a>>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l3_hint: Option<Attribute<'a>>,
    pub layout: Option<Attribute<'a>>,
    #[dtype(strip = "xegpu.tensor_desc")]
    pub tensor_desc_ty: Type<'a>,
    #[dtype(is = index)]
    pub offsets_ty: Type<'a>,
    pub value: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for LoadNdOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::hints(ssa, op, false)?;
            super::Rules::nd_offsets(ssa, op, 0)?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept load_nd_accept_0 {
            input: r#"func.func @load_nd_vc_3(%src: memref<8x16xf16>) {
  %1 = xegpu.create_nd_tdesc %src : memref<8x16xf16> -> !xegpu.tensor_desc<16xf16>
  %2 = xegpu.load_nd %1[0] <{packed, l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>}>
        : !xegpu.tensor_desc<16xf16> -> vector<16xf16>
  return
}
"#,
            custom: r#"module {
  func.func @load_nd_vc_3(%arg0: memref<8x16xf16>) {
    %0 = xegpu.create_nd_tdesc %arg0 : memref<8x16xf16> -> !xegpu.tensor_desc<16xf16>
    %1 = xegpu.load_nd %0[0] <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>, packed}> : !xegpu.tensor_desc<16xf16> -> vector<16xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8x16xf16>) -> (), sym_name = "load_nd_vc_3"}> ({
  ^bb0(%arg0: memref<8x16xf16>):
    %0 = "xegpu.create_nd_tdesc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<8x16xf16>) -> !xegpu.tensor_desc<16xf16>
    %1 = "xegpu.load_nd"(%0) <{const_offsets = array<i64: 0>, l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>, packed}> : (!xegpu.tensor_desc<16xf16>) -> vector<16xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_nd_accept_1 {
            input: r#"gpu.module @test {
func.func @test_no_optimization_16x16(%arg0: memref<4096x4096xf16>) -> vector<16x16xf16> {
  %c0 = arith.constant 0 : index

  %tdesc = xegpu.create_nd_tdesc %arg0 : memref<4096x4096xf16> -> !xegpu.tensor_desc<16x16xf16>

  %load = xegpu.load_nd %tdesc[%c0, %c0] : !xegpu.tensor_desc<16x16xf16> -> vector<16x16xf16>

  return %load : vector<16x16xf16>
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    func.func @test_no_optimization_16x16(%arg0: memref<4096x4096xf16>) -> vector<16x16xf16> {
      %c0 = arith.constant 0 : index
      %0 = xegpu.create_nd_tdesc %arg0 : memref<4096x4096xf16> -> !xegpu.tensor_desc<16x16xf16>
      %1 = xegpu.load_nd %0[%c0, %c0]  : !xegpu.tensor_desc<16x16xf16> -> vector<16x16xf16>
      return %1 : vector<16x16xf16>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (memref<4096x4096xf16>) -> vector<16x16xf16>, sym_name = "test_no_optimization_16x16"}> ({
    ^bb0(%arg0: memref<4096x4096xf16>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "xegpu.create_nd_tdesc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<4096x4096xf16>) -> !xegpu.tensor_desc<16x16xf16>
      %2 = "xegpu.load_nd"(%1, %0, %0) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>}> : (!xegpu.tensor_desc<16x16xf16>, index, index) -> vector<16x16xf16>
      "func.return"(%2) : (vector<16x16xf16>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_nd_accept_2 {
            input: r#"gpu.module @test {
func.func @test_no_optimization_with_transpose(%arg0: memref<4096x4096xf32>) -> vector<32x32xf32> {
  %c0 = arith.constant 0 : index

  %tdesc = xegpu.create_nd_tdesc %arg0 : memref<4096x4096xf32> -> !xegpu.tensor_desc<32x32xf32>

  %load = xegpu.load_nd %tdesc[%c0, %c0] <{transpose = array<i64: 1, 0>}> : !xegpu.tensor_desc<32x32xf32> -> vector<32x32xf32>

  return %load : vector<32x32xf32>
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    func.func @test_no_optimization_with_transpose(%arg0: memref<4096x4096xf32>) -> vector<32x32xf32> {
      %c0 = arith.constant 0 : index
      %0 = xegpu.create_nd_tdesc %arg0 : memref<4096x4096xf32> -> !xegpu.tensor_desc<32x32xf32>
      %1 = xegpu.load_nd %0[%c0, %c0] <{transpose = array<i64: 1, 0>}> : !xegpu.tensor_desc<32x32xf32> -> vector<32x32xf32>
      return %1 : vector<32x32xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (memref<4096x4096xf32>) -> vector<32x32xf32>, sym_name = "test_no_optimization_with_transpose"}> ({
    ^bb0(%arg0: memref<4096x4096xf32>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "xegpu.create_nd_tdesc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<4096x4096xf32>) -> !xegpu.tensor_desc<32x32xf32>
      %2 = "xegpu.load_nd"(%1, %0, %0) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, transpose = array<i64: 1, 0>}> : (!xegpu.tensor_desc<32x32xf32>, index, index) -> vector<32x32xf32>
      "func.return"(%2) : (vector<32x32xf32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify load_nd_reject_verify_3 {
            input: r#"func.func @subgroup_load_nd_offset_1(%src: memref<4x8x16xf16>, %x : index) {
  %1 = xegpu.create_nd_tdesc %src: memref<4x8x16xf16> -> !xegpu.tensor_desc<16xf16>
  %2 = xegpu.load_nd %1[0, 0] : !xegpu.tensor_desc<16xf16> -> vector<16xf16>
  return
}
"#,
            error: r#"'xegpu.load_nd' op Mismatched ranks between offsets and tensor descriptor"#,
        }
        reject_verify load_nd_reject_verify_4 {
            input: r#"func.func @load_nd_vc_1(%src: memref<8x16xf16>) {
  %1 = xegpu.create_nd_tdesc %src : memref<8x16xf16> -> !xegpu.tensor_desc<8x16xf16>
  %2 = xegpu.load_nd %1[0, 0] <{l1_hint = #xegpu.cache_hint<write_back>}>
      : !xegpu.tensor_desc<8x16xf16> -> vector<4x16x2xf16>
  return
}
"#,
            error: r#"'xegpu.load_nd' op invalid l1_hint: #xegpu.cache_hint<write_back>"#,
        }
        accept load_nd_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8x16xf16>) -> (), sym_name = "load_nd_vc_3"}> ({
  ^bb0(%arg0: memref<8x16xf16>):
    %0 = "xegpu.create_nd_tdesc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<8x16xf16>) -> !xegpu.tensor_desc<16xf16>
    %1 = "xegpu.load_nd"(%0) <{const_offsets = array<i64: 0>, l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>, packed, l3_hint = #xegpu.cache_hint<cached>}> : (!xegpu.tensor_desc<16xf16>) -> vector<16xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @load_nd_vc_3(%arg0: memref<8x16xf16>) {
    %0 = xegpu.create_nd_tdesc %arg0 : memref<8x16xf16> -> !xegpu.tensor_desc<16xf16>
    %1 = xegpu.load_nd %0[0] <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>, l3_hint = #xegpu.cache_hint<cached>, packed}> : !xegpu.tensor_desc<16xf16> -> vector<16xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8x16xf16>) -> (), sym_name = "load_nd_vc_3"}> ({
  ^bb0(%arg0: memref<8x16xf16>):
    %0 = "xegpu.create_nd_tdesc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<8x16xf16>) -> !xegpu.tensor_desc<16xf16>
    %1 = "xegpu.load_nd"(%0) <{const_offsets = array<i64: 0>, l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>, l3_hint = #xegpu.cache_hint<cached>, packed}> : (!xegpu.tensor_desc<16xf16>) -> vector<16xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_nd_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8x16xf16>) -> (), sym_name = "load_nd_vc_3"}> ({
  ^bb0(%arg0: memref<8x16xf16>):
    %0 = "xegpu.create_nd_tdesc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<8x16xf16>) -> !xegpu.tensor_desc<16xf16>
    %1 = "xegpu.load_nd"(%0) <{const_offsets = array<i64: 0>, l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>, packed, layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>}> : (!xegpu.tensor_desc<16xf16>) -> vector<16xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @load_nd_vc_3(%arg0: memref<8x16xf16>) {
    %0 = xegpu.create_nd_tdesc %arg0 : memref<8x16xf16> -> !xegpu.tensor_desc<16xf16>
    %1 = xegpu.load_nd %0[0] <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>, layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, packed}> : !xegpu.tensor_desc<16xf16> -> vector<16xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8x16xf16>) -> (), sym_name = "load_nd_vc_3"}> ({
  ^bb0(%arg0: memref<8x16xf16>):
    %0 = "xegpu.create_nd_tdesc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<8x16xf16>) -> !xegpu.tensor_desc<16xf16>
    %1 = "xegpu.load_nd"(%0) <{const_offsets = array<i64: 0>, l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>, layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>, packed}> : (!xegpu.tensor_desc<16xf16>) -> vector<16xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
