#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// This operation stores a `data` fragment into the shared local memory region
/// specified by a `mem_desc`. Memory descriptors of any rank (1D or higher) are supported.
///
/// This operation serves as an anchor through which users assign a layout attribute
/// to govern computation distribution.
///
/// Arguments:
///  - `mem_desc`: the memory descriptor specifying the SLM region.
///  - `offsets`: the coordinates within the memory descriptor where the data will be written.
///  - `data`: the values to be stored.
///  - `subgroup_block_io`: [optional] An attribute indicating that the operation can be lowered
///     to a subgroup block store. When this attribute is present, the offsets are subgroup-uniform
///     across all lanes. Only used on subgroup and lane level.
///  - `layout`: [optional] Describes the expected layout of the `mem_desc` operand as well as
///     the value to be stored (they are identical). Only valid at workgroup and subgroup levels.
///
/// Example (1D):
/// ```mlir
///     xegpu.store_matrix %1, %0[%c0] : vector<16xf16>, !xegpu.mem_desc<64xf16>, index
/// ```
///
/// Example (Workgroup level, 2D):
/// ```mlir
///     %c0 = arith.constant 0 : index
///     xegpu.store_matrix %1, %0[%c0, %c0] <{
///             layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [32, 16]> }>
///       : vector<128x128xf16>, !xegpu.mem_desc<128x128xf16>>, index, index
/// ```
#[mlir::op(
    "xegpu.store_matrix",
    verifier,
    format = "$data `,` $mem_desc `` custom<DynamicIndexList>($offsets, $const_offsets) prop-dict attr-dict `` `:` type($data, $mem_desc, $offsets)",
    effects(write(op)),
    ods(
        "const_offsets" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "subgroup_block_io" = C::Unit
    ),
    types(
        "data" = Tp::Or(&[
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
        "mem_desc" = Tp::Dialect("xegpu.mem_desc"),
        "offsets" = Tp::Index
    ),
    matches("all of {mem_desc, data} have same element type" = Same(
        What::Elem,
        &[
            "mem_desc",
            "data"
        ]
    ))
)]
pub struct StoreMatrixOp<'a> {
    #[slot(data_ty)]
    pub data: ValueId,
    #[slot(mem_desc_ty)]
    pub mem_desc: ValueId,
    #[slot(offsets_ty)]
    pub offsets: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub const_offsets: Attribute<'a>,
    pub subgroup_block_io: bool,
    pub layout: Option<Attribute<'a>>,
    pub data_ty: Type<'a>,
    #[dtype(strip = "xegpu.mem_desc")]
    pub mem_desc_ty: Type<'a>,
    #[dtype(is = index)]
    pub offsets_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for StoreMatrixOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::matrix(ssa, op, false)?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept store_matrix_accept_0 {
            input: r#"gpu.module @test {
func.func @store_matrix(%arg0: !xegpu.mem_desc<16x64xf16>) {
  %cst = arith.constant dense<0.0000> : vector<16x16xf16>
  xegpu.store_matrix %cst, %arg0[8, 8]: vector<16x16xf16>, !xegpu.mem_desc<16x64xf16>
  return
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    func.func @store_matrix(%arg0: !xegpu.mem_desc<16x64xf16>) {
      %cst = arith.constant dense<0.000000e+00> : vector<16x16xf16>
      xegpu.store_matrix %cst, %arg0[8, 8] : vector<16x16xf16>, !xegpu.mem_desc<16x64xf16>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (!xegpu.mem_desc<16x64xf16>) -> (), sym_name = "store_matrix"}> ({
    ^bb0(%arg0: !xegpu.mem_desc<16x64xf16>):
      %0 = "arith.constant"() <{value = dense<0.000000e+00> : vector<16x16xf16>}> : () -> vector<16x16xf16>
      "xegpu.store_matrix"(%0, %arg0) <{const_offsets = array<i64: 8, 8>}> : (vector<16x16xf16>, !xegpu.mem_desc<16x64xf16>) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_matrix_accept_1 {
            input: r#"gpu.module @test {
func.func @store_matrix(%arg0: !xegpu.mem_desc<16x64xf16>) {
  %cst = arith.constant dense<0.0000> : vector<16x16xf16>
  xegpu.store_matrix %cst, %arg0[8, 8]: vector<16x16xf16>, !xegpu.mem_desc<16x64xf16>

  return
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    func.func @store_matrix(%arg0: !xegpu.mem_desc<16x64xf16>) {
      %cst = arith.constant dense<0.000000e+00> : vector<16x16xf16>
      xegpu.store_matrix %cst, %arg0[8, 8] : vector<16x16xf16>, !xegpu.mem_desc<16x64xf16>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (!xegpu.mem_desc<16x64xf16>) -> (), sym_name = "store_matrix"}> ({
    ^bb0(%arg0: !xegpu.mem_desc<16x64xf16>):
      %0 = "arith.constant"() <{value = dense<0.000000e+00> : vector<16x16xf16>}> : () -> vector<16x16xf16>
      "xegpu.store_matrix"(%0, %arg0) <{const_offsets = array<i64: 8, 8>}> : (vector<16x16xf16>, !xegpu.mem_desc<16x64xf16>) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_matrix_accept_2 {
            input: r#"gpu.module @test {
  gpu.func @store_matrix(%mem: !xegpu.mem_desc<64x128xf16>, %val: vector<64x128xf16>) kernel attributes {known_block_size = array<i32: 512, 1, 1>} {
    %c0 = arith.constant 0 : index
    xegpu.store_matrix %val, %mem[%c0, %c0] : vector<64x128xf16>, !xegpu.mem_desc<64x128xf16>, index, index
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @test {
    gpu.func @store_matrix(%arg0: !xegpu.mem_desc<64x128xf16>, %arg1: vector<64x128xf16>) kernel attributes {known_block_size = array<i32: 512, 1, 1>} {
      %c0 = arith.constant 0 : index
      xegpu.store_matrix %arg1, %arg0[%c0, %c0] : vector<64x128xf16>, !xegpu.mem_desc<64x128xf16>, index, index
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "gpu.func"() <{function_type = (!xegpu.mem_desc<64x128xf16>, vector<64x128xf16>) -> (), kernel, known_block_size = array<i32: 512, 1, 1>}> ({
    ^bb0(%arg0: !xegpu.mem_desc<64x128xf16>, %arg1: vector<64x128xf16>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      "xegpu.store_matrix"(%arg1, %arg0, %0, %0) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>}> : (vector<64x128xf16>, !xegpu.mem_desc<64x128xf16>, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "store_matrix"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify store_matrix_reject_verify_3 {
            input: r#"func.func @store_mem_desc_mismatch_element_type(%arg0: !xegpu.mem_desc<16x64xf16>, %arg1: vector<16x16xf32>) {
  xegpu.store_matrix %arg1, %arg0[8, 8] : vector<16x16xf32>, !xegpu.mem_desc<16x64xf16>
  return
}
"#,
            error: r#"'xegpu.store_matrix' op failed to verify that all of {mem_desc, data} have same element type"#,
        }
        accept store_matrix_cover_0 {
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
        accept store_matrix_cover_1 {
            input: r#"gpu.module @xevm_module{
  gpu.func @load_store_matrix_3(%arg0: !xegpu.mem_desc<32x32xf32, #xegpu.mem_layout<stride = [1, 32], block = [16, 1]>>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %1 = xegpu.load_matrix %arg0[%c0, %c1] {subgroup_block_io, layout = #xegpu.layout<lane_layout = [16, 1], lane_data = [1, 1]>} :
      !xegpu.mem_desc<32x32xf32, #xegpu.mem_layout<stride = [1, 32], block = [16, 1]>>, index, index -> vector<16x2xf32>
    xegpu.store_matrix %1, %arg0[%c0, %c1] {subgroup_block_io, layout = #xegpu.layout<lane_layout = [16, 1], lane_data = [1, 1]>} :
      vector<16x2xf32>, !xegpu.mem_desc<32x32xf32, #xegpu.mem_layout<stride = [1, 32], block = [16, 1]>>, index, index
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @xevm_module {
    gpu.func @load_store_matrix_3(%arg0: !xegpu.mem_desc<32x32xf32, #xegpu.mem_layout<block = [16, 1], stride = [1, 32]>>) {
      %c0 = arith.constant 0 : index
      %c1 = arith.constant 1 : index
      %0 = xegpu.load_matrix %arg0[%c0, %c1] <{layout = #xegpu.layout<lane_layout = [16, 1], lane_data = [1, 1]>, subgroup_block_io}>: !xegpu.mem_desc<32x32xf32, #xegpu.mem_layout<block = [16, 1], stride = [1, 32]>>, index, index -> vector<16x2xf32>
      xegpu.store_matrix %0, %arg0[%c0, %c1] <{layout = #xegpu.layout<lane_layout = [16, 1], lane_data = [1, 1]>, subgroup_block_io}>: vector<16x2xf32>, !xegpu.mem_desc<32x32xf32, #xegpu.mem_layout<block = [16, 1], stride = [1, 32]>>, index, index
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "xevm_module"}> ({
    "gpu.func"() <{function_type = (!xegpu.mem_desc<32x32xf32, #xegpu.mem_layout<block = [16, 1], stride = [1, 32]>>) -> ()}> ({
    ^bb0(%arg0: !xegpu.mem_desc<32x32xf32, #xegpu.mem_layout<block = [16, 1], stride = [1, 32]>>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "arith.constant"() <{value = 1 : index}> : () -> index
      %2 = "xegpu.load_matrix"(%arg0, %0, %1) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, layout = #xegpu.layout<lane_layout = [16, 1], lane_data = [1, 1]>, subgroup_block_io}> : (!xegpu.mem_desc<32x32xf32, #xegpu.mem_layout<block = [16, 1], stride = [1, 32]>>, index, index) -> vector<16x2xf32>
      "xegpu.store_matrix"(%2, %arg0, %0, %1) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, layout = #xegpu.layout<lane_layout = [16, 1], lane_data = [1, 1]>, subgroup_block_io}> : (vector<16x2xf32>, !xegpu.mem_desc<32x32xf32, #xegpu.mem_layout<block = [16, 1], stride = [1, 32]>>, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "load_store_matrix_3"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
