#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// This operation loads a block of data from shared local memory (SLM) as specified
/// by the provided `mem_desc`. Memory descriptors of any rank (1D or higher) are supported.
///
/// This operation serves as an anchor through which users assign a layout attribute
/// to govern computation distribution.
///
/// Arguments:
///  - `mem_desc`: the memory descriptor identifying the SLM region.
///  - `offsets`: the coordinates within the memory descriptor to read from.
///  - `subgroup_block_io`: [optional] An attribute indicating that the operation can be lowered
///     to a subgroup block load. When this attribute is present, the offsets are subgroup-uniform
///     across all lanes. Only used on subgroup and lane level.
///  - `layout`: [optional] Describes the expected layout of the `mem_desc` operand as well as
///   the result of load (they are identical).
///     Only valid at workgroup and subgroup levels.
///
/// Results:
///  - `res`: the elements loaded from SLM.
///
/// Example (1D):
/// ```mlir
///     %1 = xegpu.load_matrix %0[%c0] : !xegpu.mem_desc<64xf16>, index -> vector<16xf16>
/// ```
///
/// Example (Workgroup level, 2D):
/// ```mlir
///     %c0 = arith.constant 0 : index
///     %1 = xegpu.load_matrix %0[%c0, %c0] <{
///             layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [32, 16]> }>
///       : !xegpu.mem_desc<128x128xf16, #xegpu.mem_layout<stride = [1, 128], block = [16, 16]>>
///       , index, index -> vector<128x128xf16>
/// ```
#[mlir::op(
    "xegpu.load_matrix",
    verifier,
    format = "$mem_desc `` custom<DynamicIndexList>($offsets, $const_offsets) prop-dict attr-dict `` `:` type($mem_desc, $offsets) `->` qualified(type($res))",
    results(res),
    effects(read(op)),
    ods(
        "const_offsets" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "subgroup_block_io" = C::Unit
    ),
    types(
        "mem_desc" = Tp::Dialect("xegpu.mem_desc"),
        "offsets" = Tp::Index,
        "res" = Tp::Or(&[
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
    ),
    matches("all of {mem_desc, res} have same element type" = Same(
        What::Elem,
        &[
            "mem_desc",
            "res"
        ]
    ))
)]
pub struct LoadMatrixOp<'a> {
    #[slot(mem_desc_ty)]
    pub mem_desc: ValueId,
    #[slot(offsets_ty)]
    pub offsets: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub const_offsets: Attribute<'a>,
    pub subgroup_block_io: bool,
    pub layout: Option<Attribute<'a>>,
    #[dtype(strip = "xegpu.mem_desc")]
    pub mem_desc_ty: Type<'a>,
    #[dtype(is = index)]
    pub offsets_ty: Type<'a>,
    pub res: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for LoadMatrixOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::matrix(ssa, op, true)?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept load_matrix_accept_0 {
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
        accept load_matrix_accept_1 {
            input: r#"gpu.module @test{
  func.func @load_store_matrix(%arg0: !xegpu.mem_desc<64x128xf32>, %arg1: i1) {
    %c0 = arith.constant 0 : index
    scf.if %arg1 {
      %0 = xegpu.load_matrix %arg0[%c0, %c0] : !xegpu.mem_desc<64x128xf32>, index, index -> vector<2x1xf32>
      xegpu.store_matrix %0, %arg0[%c0, %c0] : vector<2x1xf32>, !xegpu.mem_desc<64x128xf32>, index, index
    }
    return
  }
}
"#,
            custom: r#"module {
  gpu.module @test {
    func.func @load_store_matrix(%arg0: !xegpu.mem_desc<64x128xf32>, %arg1: i1) {
      %c0 = arith.constant 0 : index
      scf.if %arg1 {
        %0 = xegpu.load_matrix %arg0[%c0, %c0] : !xegpu.mem_desc<64x128xf32>, index, index -> vector<2x1xf32>
        xegpu.store_matrix %0, %arg0[%c0, %c0] : vector<2x1xf32>, !xegpu.mem_desc<64x128xf32>, index, index
      }
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (!xegpu.mem_desc<64x128xf32>, i1) -> (), sym_name = "load_store_matrix"}> ({
    ^bb0(%arg0: !xegpu.mem_desc<64x128xf32>, %arg1: i1):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      "scf.if"(%arg1) ({
        %1 = "xegpu.load_matrix"(%arg0, %0, %0) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>}> : (!xegpu.mem_desc<64x128xf32>, index, index) -> vector<2x1xf32>
        "xegpu.store_matrix"(%1, %arg0, %0, %0) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>}> : (vector<2x1xf32>, !xegpu.mem_desc<64x128xf32>, index, index) -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_matrix_accept_2 {
            input: r#"gpu.module @test {
  gpu.func @convert_layout(%arg0: !xegpu.mem_desc<32x128xf32>) {
    %c0 = arith.constant 0 : index
    %1 = xegpu.load_matrix %arg0[%c0, %c0] : !xegpu.mem_desc<32x128xf32>, index, index -> vector<32x128xf32>
    %2 = xegpu.convert_layout %1
       <{input_layout = #xegpu.layout<sg_layout=[4, 8], sg_data=[8, 16]>,
        target_layout = #xegpu.layout<sg_layout=[4, 8], sg_data=[8, 16]>}>
       : vector<32x128xf32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @test {
    gpu.func @convert_layout(%arg0: !xegpu.mem_desc<32x128xf32>) {
      %c0 = arith.constant 0 : index
      %0 = xegpu.load_matrix %arg0[%c0, %c0] : !xegpu.mem_desc<32x128xf32>, index, index -> vector<32x128xf32>
      %1 = xegpu.convert_layout %0 <{input_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 16]>, target_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 16]>}> : vector<32x128xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "gpu.func"() <{function_type = (!xegpu.mem_desc<32x128xf32>) -> ()}> ({
    ^bb0(%arg0: !xegpu.mem_desc<32x128xf32>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "xegpu.load_matrix"(%arg0, %0, %0) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>}> : (!xegpu.mem_desc<32x128xf32>, index, index) -> vector<32x128xf32>
      %2 = "xegpu.convert_layout"(%1) <{input_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 16]>, target_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 16]>}> : (vector<32x128xf32>) -> vector<32x128xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "convert_layout"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify load_matrix_reject_verify_3 {
            input: r#"func.func @load_mem_desc_mismatch_element_type(%arg0: !xegpu.mem_desc<16x64xf16>) {
  %data = xegpu.load_matrix %arg0[8, 8]: !xegpu.mem_desc<16x64xf16> -> vector<8x16xf32>
  return
}
"#,
            error: r#"'xegpu.load_matrix' op failed to verify that all of {mem_desc, res} have same element type"#,
        }
        accept load_matrix_cover_0 {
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
