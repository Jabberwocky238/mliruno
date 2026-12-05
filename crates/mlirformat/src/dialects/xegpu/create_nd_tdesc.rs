#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.create_nd_tdesc`: Create nd-tensor descriptor operation
///
/// The "create_nd_tdesc" operation creates a TensorDescType which represents
/// a sub-view of a 1D/2D memory region inside the one or two innermost dimensions
/// of the source. (It can be extended to support n-D memory region if needed in
/// future). Elements in the subview continuous in each dimension. It encodes the
/// following important information for supporting Intel hardware features:
///
/// Arguments:
/// - `source`: an object representing (starting address/pointer of) a memory region.
///    It can be either a memref object, or simply a pointer represented by uint64_t type.
///    For the case of dynamic memrefs or pointer, the shape and layout information of the
///    memory region should be explicitly passed via `shape` and `strides` parameters.
///
/// - `shape`: the shape information of the memory region pointed by the "source". It is
///      typically encoded via the MemRefType of the source, e.g., memref<4096x4096xf16>.
///     But if "source" is simply a pointer represented as uint64_t type, or a memref
///     type without shape information e.g., memref<?x?xf16>, the shape information has
///     to be explicitly passed via the "shape" and "const_shape" arguments.
///
/// - `strides`: the strides of the memory region pointed by the "source". Similar to shape,
///     it is typically encoded via the MemRefType of the source too. But if "source" is
///     simply a pointer represented as uint64_t type, or a memref type without shape
///     information e.g., memref<?x?xf16>, the strides information has to be explicitly
///     passed via the "strides" and "const_strides" argument.
///
/// Results:
/// - `res`: nd tensor descriptor
///
/// Example 1 (suppose the tensor shape inferred by the compiler is 8x16):
/// ```mlir
/// %0 = memref.alloc() : memref<1024x1024xf32>
/// %1 = xegpu.create_nd_tdesc %0 : memref<1024x1024xf32> -> TensorDesc<8x16xf32>
/// ```
///
/// Example 2 (suppose the tensor shape inferred by the compiler is 8x16):
/// ```mlir
/// %0 = memref.alloc(%h, %w) : memref<?x?xf32>
/// %c1 = arith.constant 1 : index
/// %1 = xegpu.create_nd_tdesc %0, shape:[%h, %w], strides:[%w, %c1]: memref<?x?xf32> -> TensorDesc<8x16xf32>
/// ```
///
/// Example 3 (suppose the tensor shape inferred by the compiler is 8x16):
/// ```mlir
/// %0 = ... : ui64
/// %c1 = arith.constant 1 : index
/// %1 = xegpu.create_nd_tdesc %0, shape:[%h, %w], strides:[%w, %c1]: ui64 -> TensorDesc<8x16xf32>
/// ```
#[mlir::op(
    "xegpu.create_nd_tdesc",
    verifier,
    format = "$source `` (`,` `shape` `:` custom<DynamicIndexList>($shape, $const_shape)^ `,` `strides``:` custom<DynamicIndexList>($strides, $const_strides))? attr-dict `:` type($source) `->` qualified(type($TensorDesc))",
    results(tensor_desc),
    traits(
        AlwaysSpeculatableImplTrait,
        AttrSizedOperandSegments,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "const_shape" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "const_strides" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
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
                    Cmp::Ge,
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
        "shape" = Tp::Index,
        "strides" = Tp::Index,
        "TensorDesc" = Tp::Dialect("xegpu.tensor_desc")
    )
)]
pub struct CreateNdDescOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(shape_ty)]
    pub shape: Vec<ValueId>,
    #[slot(strides_ty)]
    pub strides: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub const_shape: Option<Attribute<'a>>,
    #[attr(dense = "i64")]
    pub const_strides: Option<Attribute<'a>>,
    pub source_ty: Type<'a>,
    #[dtype(is = index)]
    pub shape_ty: Type<'a>,
    #[dtype(is = index)]
    pub strides_ty: Type<'a>,
    #[dtype(name = "TensorDesc", strip = "xegpu.tensor_desc")]
    pub tensor_desc: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for CreateNdDescOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            let empty = |n: &str| super::Rules::ints_of(ssa.op(op).prop(n)).is_none_or(|v| v.is_empty());
            if ssa.operands(op).first().is_some_and(|v| matches!(ssa.value_type(*v), crate::Type::Integer { .. })) && (empty("const_shape") || empty("const_strides")) {
                return Err("expecting strides and shape to be present for integer source.".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept create_nd_tdesc_accept_0 {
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
        accept create_nd_tdesc_accept_1 {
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
        accept create_nd_tdesc_accept_2 {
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
        reject_verify create_nd_tdesc_reject_verify_3 {
            input: r#"func.func @create_nd_tdesc_8(%src: ui64) {
  %1 = xegpu.create_nd_tdesc %src : ui64-> !xegpu.tensor_desc<128x128xf32>
  return
}
"#,
            error: r#"'xegpu.create_nd_tdesc' op expecting strides and shape to be present for integer source."#,
        }
        reject_verify create_nd_tdesc_reject_verify_4 {
            input: r#"func.func @create_nd_tdesc_9(%src: ui64) {
  %1 = xegpu.create_nd_tdesc %src : ui64-> !xegpu.tensor_desc<128x128xf32>
  return
}
"#,
            error: r#"'xegpu.create_nd_tdesc' op expecting strides and shape to be present for integer source."#,
        }
        reject_verify create_nd_tdesc_cover_0 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (memref<4096x4096xf16>) -> (), sym_name = "test_prefetch_nd_32x32"}> ({
    ^bb0(%arg0: memref<4096x4096xf16>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "xegpu.create_nd_tdesc"(%arg0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (memref<4096x4096xf16>, memref<4096x4096xf16>) -> !xegpu.tensor_desc<32x32xf16>
      "xegpu.prefetch_nd"(%1, %0, %0) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>}> : (!xegpu.tensor_desc<32x32xf16>, index, index) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'xegpu.create_nd_tdesc' op operand #1 must be variadic of index, but got 'memref<4096x4096xf16>'"#,
        }
        reject_verify create_nd_tdesc_cover_1 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (memref<4096x4096xf16>) -> (), sym_name = "test_prefetch_nd_32x32"}> ({
    ^bb0(%arg0: memref<4096x4096xf16>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "xegpu.create_nd_tdesc"(%arg0, %arg0) <{operandSegmentSizes = array<i32: 1, 0, 1>}> : (memref<4096x4096xf16>, memref<4096x4096xf16>) -> !xegpu.tensor_desc<32x32xf16>
      "xegpu.prefetch_nd"(%1, %0, %0) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>}> : (!xegpu.tensor_desc<32x32xf16>, index, index) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'xegpu.create_nd_tdesc' op operand #1 must be variadic of index, but got 'memref<4096x4096xf16>'"#,
        }
        accept create_nd_tdesc_variant_hand_cover_0 {
            input: r#"gpu.module @m {
  gpu.func @f(%s: memref<24x32xf32>) {
    %0 = xegpu.create_nd_tdesc %s : memref<24x32xf32> -> !xegpu.tensor_desc<8x16xf32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f(%arg0: memref<24x32xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<24x32xf32> -> !xegpu.tensor_desc<8x16xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = (memref<24x32xf32>) -> ()}> ({
    ^bb0(%arg0: memref<24x32xf32>):
      %0 = "xegpu.create_nd_tdesc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<24x32xf32>) -> !xegpu.tensor_desc<8x16xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept create_nd_tdesc_variant6_hand_cover_0 {
            input: r#"gpu.module @m {
  gpu.func @f(%p: i64) {
    %0 = xegpu.create_nd_tdesc %p, shape : [16, 32], strides : [32, 1] : i64 -> !xegpu.tensor_desc<8x16xf32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f(%arg0: i64) {
      %0 = xegpu.create_nd_tdesc %arg0, shape : [16, 32], strides : [32, 1] : i64 -> !xegpu.tensor_desc<8x16xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = (i64) -> ()}> ({
    ^bb0(%arg0: i64):
      %0 = "xegpu.create_nd_tdesc"(%arg0) <{const_shape = array<i64: 16, 32>, const_strides = array<i64: 32, 1>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i64) -> !xegpu.tensor_desc<8x16xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
