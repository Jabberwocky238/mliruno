#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.create_mem_desc`: Create a memory descriptor.
///
/// Creates a memory descriptor from a shared local memory (SLM) buffer, and xegpu
/// specific memory layout. The resulting memory descriptor has to have the same size
/// as the underlying shared local memory.
///
/// Arguments:
///  - `source` : 1D or 2D statically shaped memref, representing the raw SLM buffer. The provided memref must be contiguous.
///
/// Results:
///  - `mem_desc` : the memory descriptor (1D or higher).
///
/// Example (1D):
/// ```mlir
///   %mdesc = xegpu.create_mem_desc %mref
///     : memref<128xi8, 3> -> !xegpu.mem_desc<64xf16>
/// ```
///
/// Example (2D with layout):
/// ```mlir
///   %mdesc = xegpu.create_mem_desc %mref
///     : memref<4096xi8, 3>
///       -> !xegpu.mem_desc<32x64xf16, #xegpu.mem_layout<stride = [1, 32], block = [16, 16]>>
/// ```
#[mlir::op(
    "xegpu.create_mem_desc",
    format = "$source prop-dict attr-dict `` `:` type($source) `->` qualified(type($mem_desc))",
    results(mem_desc),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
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
                ),
                Tp::StaticShape
            ]),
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
                    2
                ),
                Tp::StaticShape
            ])
        ]),
        "mem_desc" = Tp::Dialect("xegpu.mem_desc")
    )
)]
pub struct CreateMemDescOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    #[dtype(strip = "xegpu.mem_desc")]
    pub mem_desc: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept create_mem_desc_accept_0 {
            input: r#"gpu.module @test_kernel {
  gpu.func @unroll_store_matrix(%value: vector<1x32xf32>, %arg0 : memref<32768xi8, 3>) {
    %mdesc = xegpu.create_mem_desc %arg0 : memref<32768xi8, 3> -> !xegpu.mem_desc<64x128xf32>
    xegpu.store_matrix %value, %mdesc[0, 0] {layout = #xegpu.layout<inst_data = [1, 16]>} : vector<1x32xf32>, !xegpu.mem_desc<64x128xf32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @test_kernel {
    gpu.func @unroll_store_matrix(%arg0: vector<1x32xf32>, %arg1: memref<32768xi8, 3>) {
      %0 = xegpu.create_mem_desc %arg1 : memref<32768xi8, 3> -> !xegpu.mem_desc<64x128xf32>
      xegpu.store_matrix %arg0, %0[0, 0] <{layout = #xegpu.layout<inst_data = [1, 16]>}>: vector<1x32xf32>, !xegpu.mem_desc<64x128xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_kernel"}> ({
    "gpu.func"() <{function_type = (vector<1x32xf32>, memref<32768xi8, 3>) -> ()}> ({
    ^bb0(%arg0: vector<1x32xf32>, %arg1: memref<32768xi8, 3>):
      %0 = "xegpu.create_mem_desc"(%arg1) : (memref<32768xi8, 3>) -> !xegpu.mem_desc<64x128xf32>
      "xegpu.store_matrix"(%arg0, %0) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<inst_data = [1, 16]>}> : (vector<1x32xf32>, !xegpu.mem_desc<64x128xf32>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "unroll_store_matrix"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept create_mem_desc_accept_1 {
            input: r#"gpu.module @test_kernel {
  gpu.func @unroll_load_matrix(%arg0: memref<4096xi8, 3>) -> vector<32x32xf32> {
    %0 = xegpu.create_mem_desc %arg0 : memref<4096xi8, 3> -> !xegpu.mem_desc<32x32xf32>
    %1 = xegpu.load_matrix %0[0, 0] <{layout = #xegpu.layout<inst_data = [8, 16]>}>: !xegpu.mem_desc<32x32xf32> -> vector<32x32xf32>
    gpu.return %1: vector<32x32xf32>
  }
}
"#,
            custom: r#"module {
  gpu.module @test_kernel {
    gpu.func @unroll_load_matrix(%arg0: memref<4096xi8, 3>) -> vector<32x32xf32> {
      %0 = xegpu.create_mem_desc %arg0 : memref<4096xi8, 3> -> !xegpu.mem_desc<32x32xf32>
      %1 = xegpu.load_matrix %0[0, 0] <{layout = #xegpu.layout<inst_data = [8, 16]>}>: !xegpu.mem_desc<32x32xf32> -> vector<32x32xf32>
      gpu.return %1 : vector<32x32xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_kernel"}> ({
    "gpu.func"() <{function_type = (memref<4096xi8, 3>) -> vector<32x32xf32>}> ({
    ^bb0(%arg0: memref<4096xi8, 3>):
      %0 = "xegpu.create_mem_desc"(%arg0) : (memref<4096xi8, 3>) -> !xegpu.mem_desc<32x32xf32>
      %1 = "xegpu.load_matrix"(%0) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<inst_data = [8, 16]>}> : (!xegpu.mem_desc<32x32xf32>) -> vector<32x32xf32>
      "gpu.return"(%1) : (vector<32x32xf32>) -> ()
    }) {sym_name = "unroll_load_matrix"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept create_mem_desc_accept_2 {
            input: r#"gpu.module @materializecast [#xevm.target<chip = "pvc">]{
  gpu.func @materialize_2D_single_element_vector_to_element(%dst: memref<512xi8, 3>) kernel {
    %c0 = arith.constant 0 : index
    %c0_f32 = arith.constant dense<0.0> : vector<1x1xf32>
    %49 = xegpu.create_mem_desc %dst : memref<512xi8, 3> -> !xegpu.mem_desc<8x16xf32>
    xegpu.store_matrix %c0_f32, %49[%c0, %c0] : vector<1x1xf32>, !xegpu.mem_desc<8x16xf32>, index, index
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @materializecast [#xevm.target<chip = "pvc">] {
    gpu.func @materialize_2D_single_element_vector_to_element(%arg0: memref<512xi8, 3>) kernel {
      %c0 = arith.constant 0 : index
      %cst = arith.constant dense<0.000000e+00> : vector<1x1xf32>
      %0 = xegpu.create_mem_desc %arg0 : memref<512xi8, 3> -> !xegpu.mem_desc<8x16xf32>
      xegpu.store_matrix %cst, %0[%c0, %c0] : vector<1x1xf32>, !xegpu.mem_desc<8x16xf32>, index, index
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "materializecast", targets = [#xevm.target<chip = "pvc">]}> ({
    "gpu.func"() <{function_type = (memref<512xi8, 3>) -> (), kernel}> ({
    ^bb0(%arg0: memref<512xi8, 3>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "arith.constant"() <{value = dense<0.000000e+00> : vector<1x1xf32>}> : () -> vector<1x1xf32>
      %2 = "xegpu.create_mem_desc"(%arg0) : (memref<512xi8, 3>) -> !xegpu.mem_desc<8x16xf32>
      "xegpu.store_matrix"(%1, %2, %0, %0) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>}> : (vector<1x1xf32>, !xegpu.mem_desc<8x16xf32>, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "materialize_2D_single_element_vector_to_element"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify create_mem_desc_reject_verify_3 {
            input: r#"func.func @create_mem_desc_non_slm() {
  %m = memref.alloca() {alignment = 1024} : memref<2048xi8, 1>
  %mem_desc = xegpu.create_mem_desc %m : memref<2048xi8, 1> -> !xegpu.mem_desc<16x64xf16>
  return
}
"#,
            error: r#"'xegpu.create_mem_desc' op operand #0 must be reside in share memory and statically 1d shaped memref of 1-bit signless integer or 4-bit signless integer or 8-bit signless integer or 16-bit signless integer or 32-bit signless integer or 64-bit signless integer or 1-bit signed integer or 8-bit signed integer or 16-bit signed integer or 32-bit signed integer or 64-bit signed integer or 1-bit unsigned integer or 8-bit unsigned integer or 16-bit unsigned integer or 32-bit unsigned integer or 64-bit unsigned integer or f4E2M1FN type or f8E4M3FN type or f8E5M2 type or f8E8M0FNU type or 16-bit float or 32-bit float or 64-bit float or bfloat16 type or tf32 type values  or reside in share memory and statically 2d shaped memref of 1-bit signless integer or 4-bit signless integer or 8-bit signless integer or 16-bit signless integer or 32-bit signless integer or 64-bit signless integer or 1-bit signed integer or 8-bit signed integer or 16-bit signed integer or 32-bit signed integer or 64-bit signed integer or 1-bit unsigned integer or 8-bit unsigned integer or 16-bit unsigned integer or 32-bit unsigned integer or 64-bit unsigned integer or f4E2M1FN type or f8E4M3FN type or f8E5M2 type or f8E8M0FNU type or 16-bit float or 32-bit float or 64-bit float or bfloat16 type or tf32 type values , but got 'memref<2048xi8, 1>'"#,
        }
        reject_verify create_mem_desc_reject_verify_4 {
            input: r#"func.func @create_mem_desc_mismatch_sizes() {
  %m = memref.alloca() {alignment = 1024} : memref<2048xi8, 3>
  %mem_desc = xegpu.create_mem_desc %m : memref<2048xi8, 3> -> !xegpu.mem_desc<16x32xf16>
  return
}
"#,
            error: r#"'xegpu.create_mem_desc' op failed to verify that all of {source, mem_desc} have same size in bits"#,
        }
    }
}
