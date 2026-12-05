#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.store_nd`: stores a n-D block register region back to memory
///
/// StoreNdOp essentially mimics the hardware block write instruction io
/// write a block of data from register into the memory region as described
/// by the TensorDesc. It takes a set of optional cache hints for each level
/// of cache, L1, L2 and L3. If hardware does not have a correspoding cache,
/// Corresponding cache hint attribute will be masked.
///
/// The tensor descriptor can be 1D, 2D, 3D, or higher dimensional. When the
/// tensor descriptor has more than 2 dimensions, the leading dimensions are
/// treated as **batch dimensions** that are unrolled to unit dimensions during
/// lowering. At the subgroup level, the store_nd operation executes at 2D
/// granularity to match the 2D block IO hardware support. The value vector
/// must have the same shape as the tensor descriptor. The number of offset
/// indices must match the rank of the tensor descriptor.
///
/// At lane level, the input vector represents the data to be stored by each lane.
///
/// This operation serves as an anchor through which users assign a layout attribute
/// to govern computation distribution.
///
/// Arguments:
///
/// - `value`: A vector value representing the tensor tile to be stored. Can be
///   1D, 2D, 3D, or higher dimensional where leading dimensions are batch dimensions.
///
/// - `TensorDesc`: A tensor descriptor specifying the base nd-region of memory and
///   the tensor tile to be stored. Can be 1D, 2D, 3D, or higher dimensional
///   where leading dimensions are batch dimensions.
///
/// - `offsets`: Index values representing per-dimension offsets from the base position
///   encoded in `TensorDesc`. They are encoded via `offsets` and `const_offsets`.
///   The number of offsets must match the tensor descriptor rank.
///
/// - `l1_hint`, `l2_hint`, `l3_hint`: [optional] Cache-hint attributes indicating the
///   desired behavior at the L1, L2, and L3 cache levels.
///
/// - `layout`: [optional] Describes the expected layout of the `tensor_desc` operand as well as
///   the value to be stored (they are identical). Only valid at workgroup and subgroup levels.
///
/// Example 1 (Workgroup level, 2D):
/// ```mlir
///   xegpu.store_nd %3, %2 {l1_hint = #xegpu.cache_hint<uncached>,
///                          l2_hint = #xegpu.cache_hint<write_back>,
///                          l3_hint = #xegpu.cache_hint<write_through>,
///                          layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32]>}
///                          : vector<32x256xf16>, !xegpu.tensor_desc<32x256xf16>
/// ```
///
/// Example 2 (lane level, 2D):
/// ```mlir
///   xegpu.store_nd %3, %2 {l1_hint = #xegpu.cache_hint<uncached>,
///                          l2_hint = #xegpu.cache_hint<write_back>,
///                          l3_hint = #xegpu.cache_hint<write_through>}
///                          : vector<8xf16>, !xegpu.tensor_desc<8x16xf16>
/// ```
///
/// Example 3 (3D with batch dimension):
/// ```mlir
///   // Store 4 independent 8x16 blocks
///   xegpu.store_nd %value, %tdesc[0, 0, 0] <{l1_hint = #xegpu.cache_hint<write_back>}>
///     : vector<4x8x16xf16>, !xegpu.tensor_desc<4x8x16xf16>
/// ```
#[mlir::op(
    "xegpu.store_nd",
    verifier,
    format = "$value `,` $TensorDesc `` custom<DynamicIndexList>($offsets, $const_offsets) prop-dict attr-dict `:` type($value) `,` qualified(type($TensorDesc))",
    effects(write(op)),
    ods(
        "const_offsets" = C::DenseArray {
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
    types(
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
        ]),
        "TensorDesc" = Tp::Dialect("xegpu.tensor_desc"),
        "offsets" = Tp::Index
    ),
    matches("all of {value, TensorDesc} have same element type" = Same(
        What::Elem,
        &[
            "value",
            "TensorDesc"
        ]
    ))
)]
pub struct StoreNdOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(tensor_desc_ty, name = "TensorDesc")]
    pub tensor_desc: ValueId,
    #[slot(offsets_ty)]
    pub offsets: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub const_offsets: Attribute<'a>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l1_hint: Option<Attribute<'a>>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l2_hint: Option<Attribute<'a>>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l3_hint: Option<Attribute<'a>>,
    pub layout: Option<Attribute<'a>>,
    pub value_ty: Type<'a>,
    #[dtype(strip = "xegpu.tensor_desc")]
    pub tensor_desc_ty: Type<'a>,
    #[dtype(is = index)]
    pub offsets_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for StoreNdOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::hints(ssa, op, true)?;
            super::Rules::nd_offsets(ssa, op, 1)?;
            super::Rules::store_nd_shape(ssa, op)?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept store_nd_accept_0 {
            input: r#"gpu.module @test {

func.func @vector_broadcast_scalar_to_vector(%arg0: !xegpu.tensor_desc<16x16xf16>) {
  %cst = arith.constant 0.0000 : f16
  %6 = vector.broadcast %cst : f16 to vector<16x16xf16>
  xegpu.store_nd %6, %arg0[0, 0]  : vector<16x16xf16>, !xegpu.tensor_desc<16x16xf16>
  return
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    func.func @vector_broadcast_scalar_to_vector(%arg0: !xegpu.tensor_desc<16x16xf16>) {
      %cst = arith.constant 0.000000e+00 : f16
      %0 = vector.broadcast %cst : f16 to vector<16x16xf16>
      xegpu.store_nd %0, %arg0[0, 0]  : vector<16x16xf16>, !xegpu.tensor_desc<16x16xf16>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (!xegpu.tensor_desc<16x16xf16>) -> (), sym_name = "vector_broadcast_scalar_to_vector"}> ({
    ^bb0(%arg0: !xegpu.tensor_desc<16x16xf16>):
      %0 = "arith.constant"() <{value = 0.000000e+00 : f16}> : () -> f16
      %1 = "vector.broadcast"(%0) : (f16) -> vector<16x16xf16>
      "xegpu.store_nd"(%1, %arg0) <{const_offsets = array<i64: 0, 0>}> : (vector<16x16xf16>, !xegpu.tensor_desc<16x16xf16>) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_nd_accept_1 {
            input: r#"gpu.module @test {
func.func @store_nd_with_offset_2d(%arg0: memref<256x256xf32>){
  %c32 = arith.constant 32 : index
  %1 = arith.constant dense<1.000000e+00> : vector<16x16xf32>
  %0 = xegpu.create_nd_tdesc %arg0 : memref<256x256xf32> -> !xegpu.tensor_desc<16x16xf32>
  xegpu.store_nd %1, %0[%c32, %c32] : vector<16x16xf32>, !xegpu.tensor_desc<16x16xf32>
  return
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    func.func @store_nd_with_offset_2d(%arg0: memref<256x256xf32>) {
      %c32 = arith.constant 32 : index
      %cst = arith.constant dense<1.000000e+00> : vector<16x16xf32>
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x256xf32> -> !xegpu.tensor_desc<16x16xf32>
      xegpu.store_nd %cst, %0[%c32, %c32]  : vector<16x16xf32>, !xegpu.tensor_desc<16x16xf32>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (memref<256x256xf32>) -> (), sym_name = "store_nd_with_offset_2d"}> ({
    ^bb0(%arg0: memref<256x256xf32>):
      %0 = "arith.constant"() <{value = 32 : index}> : () -> index
      %1 = "arith.constant"() <{value = dense<1.000000e+00> : vector<16x16xf32>}> : () -> vector<16x16xf32>
      %2 = "xegpu.create_nd_tdesc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x256xf32>) -> !xegpu.tensor_desc<16x16xf32>
      "xegpu.store_nd"(%1, %2, %0, %0) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>}> : (vector<16x16xf32>, !xegpu.tensor_desc<16x16xf32>, index, index) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_nd_accept_2 {
            input: r#"gpu.module @test {
func.func @complete_store_nd_inst_data(%arg0: memref<8x32xf32>) {
  %cst = arith.constant dense<0.000000e+00> : vector<8x32xf32>
  %0 = xegpu.create_nd_tdesc %arg0 : memref<8x32xf32> -> !xegpu.tensor_desc<8x32xf32>
  xegpu.store_nd %cst, %0[0, 0] <{layout = #xegpu.layout<inst_data = [8, 16]>}> : vector<8x32xf32>, !xegpu.tensor_desc<8x32xf32>
  return
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    func.func @complete_store_nd_inst_data(%arg0: memref<8x32xf32>) {
      %cst = arith.constant dense<0.000000e+00> : vector<8x32xf32>
      %0 = xegpu.create_nd_tdesc %arg0 : memref<8x32xf32> -> !xegpu.tensor_desc<8x32xf32>
      xegpu.store_nd %cst, %0[0, 0] <{layout = #xegpu.layout<inst_data = [8, 16]>}> : vector<8x32xf32>, !xegpu.tensor_desc<8x32xf32>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (memref<8x32xf32>) -> (), sym_name = "complete_store_nd_inst_data"}> ({
    ^bb0(%arg0: memref<8x32xf32>):
      %0 = "arith.constant"() <{value = dense<0.000000e+00> : vector<8x32xf32>}> : () -> vector<8x32xf32>
      %1 = "xegpu.create_nd_tdesc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<8x32xf32>) -> !xegpu.tensor_desc<8x32xf32>
      "xegpu.store_nd"(%0, %1) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<inst_data = [8, 16]>}> : (vector<8x32xf32>, !xegpu.tensor_desc<8x32xf32>) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify store_nd_reject_verify_3 {
            input: r#"func.func @store_nd_simt(%dst: memref<24x32xf32>, %data: vector<3xf32>) {
  %1 = xegpu.create_nd_tdesc %dst : memref<24x32xf32> -> !xegpu.tensor_desc<16xf32>
  xegpu.store_nd %data, %1[0] : vector<3xf32>, !xegpu.tensor_desc<16xf32>
  return
}
"#,
            error: r#"'xegpu.store_nd' op Value shape [3] is not a valid distribution for tensor descriptor '!xegpu.tensor_desc<16xf32>'"#,
        }
        reject_verify store_nd_reject_verify_4 {
            input: r#"func.func @store_nd_vc_5(%dst: memref<24x32xf32>, %data: vector<8x1xf32>) {
  %1 = xegpu.create_nd_tdesc %dst : memref<24x32xf32> ->
    !xegpu.tensor_desc<8x16xf32>
  xegpu.store_nd %data, %1[0, 0] : vector<8x1xf32>, !xegpu.tensor_desc<8x16xf32>
  return
}
"#,
            error: r#"'xegpu.store_nd' op Value shape [8, 1] is not consistent with tensor descriptor '!xegpu.tensor_desc<8x16xf32>'"#,
        }
        accept store_nd_cover_0 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (!xegpu.tensor_desc<16x16xf16>) -> (), sym_name = "vector_broadcast_scalar_to_vector"}> ({
    ^bb0(%arg0: !xegpu.tensor_desc<16x16xf16>):
      %0 = "arith.constant"() <{value = 0.000000e+00 : f16}> : () -> f16
      %1 = "vector.broadcast"(%0) : (f16) -> vector<16x16xf16>
      "xegpu.store_nd"(%1, %arg0) <{const_offsets = array<i64: 0, 0>, l1_hint = #xegpu.cache_hint<cached>}> : (vector<16x16xf16>, !xegpu.tensor_desc<16x16xf16>) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  gpu.module @test {
    func.func @vector_broadcast_scalar_to_vector(%arg0: !xegpu.tensor_desc<16x16xf16>) {
      %cst = arith.constant 0.000000e+00 : f16
      %0 = vector.broadcast %cst : f16 to vector<16x16xf16>
      xegpu.store_nd %0, %arg0[0, 0] <{l1_hint = #xegpu.cache_hint<cached>}> : vector<16x16xf16>, !xegpu.tensor_desc<16x16xf16>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (!xegpu.tensor_desc<16x16xf16>) -> (), sym_name = "vector_broadcast_scalar_to_vector"}> ({
    ^bb0(%arg0: !xegpu.tensor_desc<16x16xf16>):
      %0 = "arith.constant"() <{value = 0.000000e+00 : f16}> : () -> f16
      %1 = "vector.broadcast"(%0) : (f16) -> vector<16x16xf16>
      "xegpu.store_nd"(%1, %arg0) <{const_offsets = array<i64: 0, 0>, l1_hint = #xegpu.cache_hint<cached>}> : (vector<16x16xf16>, !xegpu.tensor_desc<16x16xf16>) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_nd_cover_1 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (!xegpu.tensor_desc<16x16xf16>) -> (), sym_name = "vector_broadcast_scalar_to_vector"}> ({
    ^bb0(%arg0: !xegpu.tensor_desc<16x16xf16>):
      %0 = "arith.constant"() <{value = 0.000000e+00 : f16}> : () -> f16
      %1 = "vector.broadcast"(%0) : (f16) -> vector<16x16xf16>
      "xegpu.store_nd"(%1, %arg0) <{const_offsets = array<i64: 0, 0>, l2_hint = #xegpu.cache_hint<cached>}> : (vector<16x16xf16>, !xegpu.tensor_desc<16x16xf16>) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  gpu.module @test {
    func.func @vector_broadcast_scalar_to_vector(%arg0: !xegpu.tensor_desc<16x16xf16>) {
      %cst = arith.constant 0.000000e+00 : f16
      %0 = vector.broadcast %cst : f16 to vector<16x16xf16>
      xegpu.store_nd %0, %arg0[0, 0] <{l2_hint = #xegpu.cache_hint<cached>}> : vector<16x16xf16>, !xegpu.tensor_desc<16x16xf16>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (!xegpu.tensor_desc<16x16xf16>) -> (), sym_name = "vector_broadcast_scalar_to_vector"}> ({
    ^bb0(%arg0: !xegpu.tensor_desc<16x16xf16>):
      %0 = "arith.constant"() <{value = 0.000000e+00 : f16}> : () -> f16
      %1 = "vector.broadcast"(%0) : (f16) -> vector<16x16xf16>
      "xegpu.store_nd"(%1, %arg0) <{const_offsets = array<i64: 0, 0>, l2_hint = #xegpu.cache_hint<cached>}> : (vector<16x16xf16>, !xegpu.tensor_desc<16x16xf16>) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_nd_cover_2 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (!xegpu.tensor_desc<16x16xf16>) -> (), sym_name = "vector_broadcast_scalar_to_vector"}> ({
    ^bb0(%arg0: !xegpu.tensor_desc<16x16xf16>):
      %0 = "arith.constant"() <{value = 0.000000e+00 : f16}> : () -> f16
      %1 = "vector.broadcast"(%0) : (f16) -> vector<16x16xf16>
      "xegpu.store_nd"(%1, %arg0) <{const_offsets = array<i64: 0, 0>, l3_hint = #xegpu.cache_hint<cached>}> : (vector<16x16xf16>, !xegpu.tensor_desc<16x16xf16>) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  gpu.module @test {
    func.func @vector_broadcast_scalar_to_vector(%arg0: !xegpu.tensor_desc<16x16xf16>) {
      %cst = arith.constant 0.000000e+00 : f16
      %0 = vector.broadcast %cst : f16 to vector<16x16xf16>
      xegpu.store_nd %0, %arg0[0, 0] <{l3_hint = #xegpu.cache_hint<cached>}> : vector<16x16xf16>, !xegpu.tensor_desc<16x16xf16>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (!xegpu.tensor_desc<16x16xf16>) -> (), sym_name = "vector_broadcast_scalar_to_vector"}> ({
    ^bb0(%arg0: !xegpu.tensor_desc<16x16xf16>):
      %0 = "arith.constant"() <{value = 0.000000e+00 : f16}> : () -> f16
      %1 = "vector.broadcast"(%0) : (f16) -> vector<16x16xf16>
      "xegpu.store_nd"(%1, %arg0) <{const_offsets = array<i64: 0, 0>, l3_hint = #xegpu.cache_hint<cached>}> : (vector<16x16xf16>, !xegpu.tensor_desc<16x16xf16>) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
