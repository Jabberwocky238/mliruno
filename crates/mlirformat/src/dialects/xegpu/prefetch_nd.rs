#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.prefetch_nd`: prefetches a n-D block to cache
///
/// It issues an instruction to prefetch a block of data from continuous
/// memory regions to each level of the cache based on their cache policy.
///
/// The tensor descriptor can be n-dimensional. When the
/// tensor descriptor has more than 2 dimensions, the leading dimensions are
/// treated as **batch dimensions** that are unrolled to unit dimensions during
/// lowering. At the subgroup level, the prefetch_nd operation executes at 2D
/// granularity to match the 2D block IO hardware support. The number of offset
/// indices must match the rank of the tensor descriptor.
///
/// This operation serves as an anchor through which users assign a layout attribute
/// to govern computation distribution.
///
/// Arguments:
/// - `TensorDesc`: A tensor descriptor specifying the base nd-region of
///   memory and tensor tile to be prefetched. Can be 1D, 2D, 3D, or higher
///   dimensional where leading dimensions are batch dimensions.
///
/// - `offsets`: index values representing per-dimension offsets from the
///   base position encoded in `TensorDesc`. It is encoded via "offsets"
///   and "const_offsets". The number of offsets must match the tensor descriptor rank.
///
/// - `l1_hint`, `l2_hint`, `l3_hint`: [optional] An cache-hint attribute
///   indicating the desired behavior at the L1, L2, and L3 cache levels.
///
/// - `layout`: [optional] Describes the expected layout of the `tensor_desc` operand.
///    Only valid at the workgroup and subgroup levels.
///
/// Example 1 (Workgroup level, 2D):
/// ```mlir
///   %c0 = arith.constant 0 : index
///   %c1 = arith.constant 1 : index
///   xegpu.prefetch_nd %tdesc[%c0, %c1] {l1_hint = #xegpu.cache_hint<cached>,
///                             l2_hint = #xegpu.cache_hint<cached>,
///                             l3_hint = #xegpu.cache_hint<cached>,
///                             layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32]> }
///     : !xegpu.tensor_desc<32x256xf16>
/// ```
///
/// Example 2 (3D with batch dimension):
/// ```mlir
///   // Prefetch 4 independent 8x16 blocks
///   xegpu.prefetch_nd %tdesc[0, 0, 0] <{l1_hint = #xegpu.cache_hint<cached>}>
///     : !xegpu.tensor_desc<4x8x16xf16>
/// ```
#[mlir::op(
    "xegpu.prefetch_nd",
    verifier,
    format = "$TensorDesc `` custom<DynamicIndexList>($offsets, $const_offsets) prop-dict attr-dict `:` qualified(type($TensorDesc))",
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
        "TensorDesc" = Tp::Dialect("xegpu.tensor_desc"),
        "offsets" = Tp::Index
    )
)]
pub struct PrefetchNdOp<'a> {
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
    #[dtype(strip = "xegpu.tensor_desc")]
    pub tensor_desc_ty: Type<'a>,
    #[dtype(is = index)]
    pub offsets_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for PrefetchNdOp<'a> {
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
        accept prefetch_nd_accept_0 {
            input: r#"gpu.module @test {
func.func @test_prefetch_nd_32x32(%arg0: memref<4096x4096xf16>) {
  %c0 = arith.constant 0 : index

  %tdesc = xegpu.create_nd_tdesc %arg0 : memref<4096x4096xf16> -> !xegpu.tensor_desc<32x32xf16>

  xegpu.prefetch_nd %tdesc[%c0, %c0] : !xegpu.tensor_desc<32x32xf16>

  return
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    func.func @test_prefetch_nd_32x32(%arg0: memref<4096x4096xf16>) {
      %c0 = arith.constant 0 : index
      %0 = xegpu.create_nd_tdesc %arg0 : memref<4096x4096xf16> -> !xegpu.tensor_desc<32x32xf16>
      xegpu.prefetch_nd %0[%c0, %c0]  : !xegpu.tensor_desc<32x32xf16>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (memref<4096x4096xf16>) -> (), sym_name = "test_prefetch_nd_32x32"}> ({
    ^bb0(%arg0: memref<4096x4096xf16>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "xegpu.create_nd_tdesc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<4096x4096xf16>) -> !xegpu.tensor_desc<32x32xf16>
      "xegpu.prefetch_nd"(%1, %0, %0) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>}> : (!xegpu.tensor_desc<32x32xf16>, index, index) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept prefetch_nd_accept_1 {
            input: r#"gpu.module @test {
func.func @complete_prefetch_nd_inst_data(%arg0: memref<8x32xf32>) {
  %0 = xegpu.create_nd_tdesc %arg0 : memref<8x32xf32> -> !xegpu.tensor_desc<8x32xf32>
  xegpu.prefetch_nd %0[0, 0] <{l1_hint = #xegpu.cache_hint<cached>, layout = #xegpu.layout<inst_data = [8, 16]>}> : !xegpu.tensor_desc<8x32xf32>
  return
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    func.func @complete_prefetch_nd_inst_data(%arg0: memref<8x32xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<8x32xf32> -> !xegpu.tensor_desc<8x32xf32>
      xegpu.prefetch_nd %0[0, 0] <{l1_hint = #xegpu.cache_hint<cached>, layout = #xegpu.layout<inst_data = [8, 16]>}> : !xegpu.tensor_desc<8x32xf32>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (memref<8x32xf32>) -> (), sym_name = "complete_prefetch_nd_inst_data"}> ({
    ^bb0(%arg0: memref<8x32xf32>):
      %0 = "xegpu.create_nd_tdesc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<8x32xf32>) -> !xegpu.tensor_desc<8x32xf32>
      "xegpu.prefetch_nd"(%0) <{const_offsets = array<i64: 0, 0>, l1_hint = #xegpu.cache_hint<cached>, layout = #xegpu.layout<inst_data = [8, 16]>}> : (!xegpu.tensor_desc<8x32xf32>) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept prefetch_nd_accept_2 {
            input: r#"gpu.module @test {
func.func @prefetch_2d(%arg0: memref<256x256xf16>){
  %c0 = arith.constant 0 : index
  %0 = xegpu.create_nd_tdesc %arg0 : memref<256x256xf16> -> !xegpu.tensor_desc<16x16xf16>
  xegpu.prefetch_nd %0[0, 0] <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>}>: !xegpu.tensor_desc<16x16xf16>
  return
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    func.func @prefetch_2d(%arg0: memref<256x256xf16>) {
      %c0 = arith.constant 0 : index
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x256xf16> -> !xegpu.tensor_desc<16x16xf16>
      xegpu.prefetch_nd %0[0, 0] <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>}> : !xegpu.tensor_desc<16x16xf16>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (memref<256x256xf16>) -> (), sym_name = "prefetch_2d"}> ({
    ^bb0(%arg0: memref<256x256xf16>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "xegpu.create_nd_tdesc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x256xf16>) -> !xegpu.tensor_desc<16x16xf16>
      "xegpu.prefetch_nd"(%1) <{const_offsets = array<i64: 0, 0>, l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>}> : (!xegpu.tensor_desc<16x16xf16>) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify prefetch_nd_reject_verify_3 {
            input: r#"func.func @subgroup_load_nd_offset_2(%src: memref<4x8x16xf16>, %x : index) {
  %3 = xegpu.create_nd_tdesc %src: memref<4x8x16xf16> -> !xegpu.tensor_desc<8x16xf16>
  xegpu.prefetch_nd %3[0] : !xegpu.tensor_desc<8x16xf16>
  return
}
"#,
            error: r#"'xegpu.prefetch_nd' op Mismatched ranks between offsets and tensor descriptor"#,
        }
        reject_verify prefetch_nd_reject_verify_4 {
            input: r#"func.func @prefetch_nd_vc_1(%src: memref<24x32xf16>) {
  %1 = xegpu.create_nd_tdesc %src : memref<24x32xf16> -> !xegpu.tensor_desc<8x16xf16>
  xegpu.prefetch_nd %1[0, 0] <{l1_hint = #xegpu.cache_hint<write_back>}>: !xegpu.tensor_desc<8x16xf16>
  return
}
"#,
            error: r#"'xegpu.prefetch_nd' op invalid l1_hint: #xegpu.cache_hint<write_back>"#,
        }
        accept prefetch_nd_cover_0 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (memref<4096x4096xf16>) -> (), sym_name = "test_prefetch_nd_32x32"}> ({
    ^bb0(%arg0: memref<4096x4096xf16>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "xegpu.create_nd_tdesc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<4096x4096xf16>) -> !xegpu.tensor_desc<32x32xf16>
      "xegpu.prefetch_nd"(%1, %0, %0) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, l3_hint = #xegpu.cache_hint<cached>}> : (!xegpu.tensor_desc<32x32xf16>, index, index) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  gpu.module @test {
    func.func @test_prefetch_nd_32x32(%arg0: memref<4096x4096xf16>) {
      %c0 = arith.constant 0 : index
      %0 = xegpu.create_nd_tdesc %arg0 : memref<4096x4096xf16> -> !xegpu.tensor_desc<32x32xf16>
      xegpu.prefetch_nd %0[%c0, %c0] <{l3_hint = #xegpu.cache_hint<cached>}> : !xegpu.tensor_desc<32x32xf16>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (memref<4096x4096xf16>) -> (), sym_name = "test_prefetch_nd_32x32"}> ({
    ^bb0(%arg0: memref<4096x4096xf16>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "xegpu.create_nd_tdesc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<4096x4096xf16>) -> !xegpu.tensor_desc<32x32xf16>
      "xegpu.prefetch_nd"(%1, %0, %0) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, l3_hint = #xegpu.cache_hint<cached>}> : (!xegpu.tensor_desc<32x32xf16>, index, index) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
