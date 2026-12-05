#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.dpas`: It performs mma computation
///
/// DPAS performs matrix multiplication on matrix A of `mxk`
/// size, B of `kxn` size, and accumulate on matrix C of `mxn` to the same size
/// matrix.
///
/// The operands can be 2D, 3D, or 4D vectors. When the vectors have more than 2
/// dimensions, the leading dimensions are treated as **batch dimensions** that
/// must match across all operands (lhs, rhs, acc, and result). The batch
/// dimensions represent independent matrix multiplications that are executed in
/// parallel. For example:
/// - 2D: `A: vector<8x16xf16>`, `B: vector<16x16xf16>` -> `C: vector<8x16xf32>`
/// - 3D: `A: vector<4x8x16xf16>`, `B: vector<4x16x16xf16>` -> `C: vector<4x8x16xf32>`
///   (4 independent 8x16 matrix multiplications)
/// - 4D: `A: vector<2x4x8x16xf16>`, `B: vector<2x4x16x16xf16>` -> `C: vector<2x4x8x16xf32>`
///   (2x4=8 independent 8x16 matrix multiplications)
///
/// The last 2 dimensions are always the core matrix multiplication dimensions
/// (M, K for lhs; K, N for rhs; M, N for result).
///
/// In lane level code, each lane from a subgroup holds a data fragment for A, B, C and the result,
/// which are represented as 1D vectors. Please refer to [OpenCL Intel extentions]
/// (https://registry.khronos.org/OpenCL/extensions/intel/cl_intel_subgroup_matrix_multiply_accumulate.html)
/// for more details about the fragment distribution.
///
/// This operation serves as an anchor through which users assign a layout attribute
/// to govern computation distribution.
///
/// Arguments:
///
/// - `lhs`: A vector value representing the left-hand-side matrix tile (A) participating in the
///   matrix multiply. Can be 1D, 2D, 3D, or 4D where leading dimensions are batch dimensions.
///
/// - `rhs`: A vector value representing the right-hand-side matrix tile (B). Can be 1D, 2D, 3D, or 4D
///   where leading dimensions are batch dimensions.
///
/// - `acc`: [optional] A vector value representing the accumulator matrix tile (C). When present, the
///   result is computed as `lhs * rhs + acc`; otherwise, the accumulator is implicitly assumed to be zero.
///   Must have the same batch dimensions as lhs and rhs.
///
/// - `layout_a`, `layout_b`, `layout_cd`: [optional] Attributes that identify this
///   operation as anchor for operands A, B, and the accumulator/result, enabling users to assign layouts
///   that govern distribution at the subgroup and/or lane level. Only valid at workgroup and subgroup
///   level.
///
/// Example 1 (Workgroup level, 2D):
///
/// ```mlir
///   %d = xegpu.dpas %a, %b, %c <{
///       layout_a = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 128]>,
///       layout_b = #xegpu.layout<sg_layout = [4, 8], sg_data = [128, 16]>,
///       layout_cd = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16]>}
///       : vector<64x128xf16>, vector<128x128xf16>, vector<64x128xf32> -> vector<64x128xf32>
/// ```
///
/// Example 2 (Lane level, 1D):
///
/// ```mlir
///   %d = xegpu.dpas %a, %b, %c
///         :  vector<8xf16>, vector<16xf16>, vector<8xf32> -> vector<8xf32>
/// ```
///
/// Example 3 (Workgroup level, 3D with batch):
///
/// ```mlir
///   // 4 independent 8x16 matrix multiplications
///   %d = xegpu.dpas %a, %b, %c
///       : vector<4x8x16xf16>, vector<4x16x16xf16>, vector<4x8x16xf32> -> vector<4x8x16xf32>
/// ```
#[mlir::op(
    "xegpu.dpas",
    verifier,
    format = "$lhs `,` $rhs (`,` $acc^)? attr-dict `:` type($lhs)`,` type($rhs) (`,` type($acc)^)? `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::Vector]),
    types(
        "lhs" = Tp::And(&[
            Tp::FixedVector,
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
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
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
                )
            ])
        ]),
        "rhs" = Tp::And(&[
            Tp::FixedVector,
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
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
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
                )
            ])
        ]),
        "acc" = Tp::And(&[
            Tp::FixedVector,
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
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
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
                )
            ])
        ]),
        "result" = Tp::And(&[
            Tp::FixedVector,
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
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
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
                )
            ])
        ])
    ),
    matches("all of {lhs, rhs} have same element type" = Same(
        What::Elem,
        &[
            "lhs",
            "rhs"
        ]
    ))
)]
pub struct DpasOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    #[slot(acc_ty)]
    pub acc: Vec<ValueId>,
    pub layout_a: Option<Attribute<'a>>,
    pub layout_b: Option<Attribute<'a>>,
    pub layout_cd: Option<Attribute<'a>>,
    pub lhs_ty: Type<'a>,
    pub rhs_ty: Type<'a>,
    pub acc_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for DpasOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            let (ins, outs) = super::Rules::types(ssa, op);
            if let (Some(a), Some(b), Some(r)) = (ins.first().and_then(super::Rules::dims), ins.get(1).and_then(super::Rules::dims), outs.first().and_then(super::Rules::dims)) {
                super::Rules::dpas(&a, &b, &r)?;
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept dpas_accept_0 {
            input: r#"gpu.module @test_kernel [#xevm.target<chip = "pvc">] {
    func.func @dpas(%a_loaded: vector<8xf16>, %b_loaded: vector<16xf16>, %c_loaded: vector<8xf32>) -> vector<8xf32> {
        %d = xegpu.dpas %a_loaded, %b_loaded, %c_loaded
            : vector<8xf16>, vector<16xf16>, vector<8xf32> -> vector<8xf32>
        return %d : vector<8xf32>
    }
}
"#,
            custom: r#"module {
  gpu.module @test_kernel [#xevm.target<chip = "pvc">] {
    func.func @dpas(%arg0: vector<8xf16>, %arg1: vector<16xf16>, %arg2: vector<8xf32>) -> vector<8xf32> {
      %0 = xegpu.dpas %arg0, %arg1, %arg2 : vector<8xf16>, vector<16xf16>, vector<8xf32> -> vector<8xf32>
      return %0 : vector<8xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_kernel", targets = [#xevm.target<chip = "pvc">]}> ({
    "func.func"() <{function_type = (vector<8xf16>, vector<16xf16>, vector<8xf32>) -> vector<8xf32>, sym_name = "dpas"}> ({
    ^bb0(%arg0: vector<8xf16>, %arg1: vector<16xf16>, %arg2: vector<8xf32>):
      %0 = "xegpu.dpas"(%arg0, %arg1, %arg2) : (vector<8xf16>, vector<16xf16>, vector<8xf32>) -> vector<8xf32>
      "func.return"(%0) : (vector<8xf32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dpas_accept_1 {
            input: r#"gpu.module @test {

func.func @dpas_i8(%arg0: vector<8x32xi8>, %arg1: vector<32x16xi8>, %arg2: memref<8x16xi32>) {
  %c0 = arith.constant 0 : index
  %0 = xegpu.dpas %arg0, %arg1 : vector<8x32xi8>, vector<32x16xi8> -> vector<8x16xi32>
  %1 = xegpu.create_nd_tdesc %arg2 : memref<8x16xi32> -> !xegpu.tensor_desc<8x16xi32>
  xegpu.store_nd %0, %1[0, 0]  : vector<8x16xi32>, !xegpu.tensor_desc<8x16xi32>
  return
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    func.func @dpas_i8(%arg0: vector<8x32xi8>, %arg1: vector<32x16xi8>, %arg2: memref<8x16xi32>) {
      %c0 = arith.constant 0 : index
      %0 = xegpu.dpas %arg0, %arg1 : vector<8x32xi8>, vector<32x16xi8> -> vector<8x16xi32>
      %1 = xegpu.create_nd_tdesc %arg2 : memref<8x16xi32> -> !xegpu.tensor_desc<8x16xi32>
      xegpu.store_nd %0, %1[0, 0]  : vector<8x16xi32>, !xegpu.tensor_desc<8x16xi32>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (vector<8x32xi8>, vector<32x16xi8>, memref<8x16xi32>) -> (), sym_name = "dpas_i8"}> ({
    ^bb0(%arg0: vector<8x32xi8>, %arg1: vector<32x16xi8>, %arg2: memref<8x16xi32>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "xegpu.dpas"(%arg0, %arg1) : (vector<8x32xi8>, vector<32x16xi8>) -> vector<8x16xi32>
      %2 = "xegpu.create_nd_tdesc"(%arg2) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<8x16xi32>) -> !xegpu.tensor_desc<8x16xi32>
      "xegpu.store_nd"(%1, %2) <{const_offsets = array<i64: 0, 0>}> : (vector<8x16xi32>, !xegpu.tensor_desc<8x16xi32>) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dpas_accept_2 {
            input: r#"gpu.module @test {
func.func @complete_dpas_inst_data(%arg0: vector<8x16xf16>, %arg1: vector<16x16xf16>) {
  %cst = arith.constant dense<0.000000e+00> : vector<8x16xf32>
  %0 = xegpu.dpas %arg0, %arg1, %cst {
      layout_a = #xegpu.layout<inst_data = [8, 16]>,
      layout_b = #xegpu.layout<inst_data = [16, 16]>,
      layout_cd = #xegpu.layout<inst_data = [8, 16]>}
      : vector<8x16xf16>, vector<16x16xf16>, vector<8x16xf32> -> vector<8x16xf32>
  return
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    func.func @complete_dpas_inst_data(%arg0: vector<8x16xf16>, %arg1: vector<16x16xf16>) {
      %cst = arith.constant dense<0.000000e+00> : vector<8x16xf32>
      %0 = xegpu.dpas %arg0, %arg1, %cst {layout_a = #xegpu.layout<inst_data = [8, 16]>, layout_b = #xegpu.layout<inst_data = [16, 16]>, layout_cd = #xegpu.layout<inst_data = [8, 16]>} : vector<8x16xf16>, vector<16x16xf16>, vector<8x16xf32> -> vector<8x16xf32>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (vector<8x16xf16>, vector<16x16xf16>) -> (), sym_name = "complete_dpas_inst_data"}> ({
    ^bb0(%arg0: vector<8x16xf16>, %arg1: vector<16x16xf16>):
      %0 = "arith.constant"() <{value = dense<0.000000e+00> : vector<8x16xf32>}> : () -> vector<8x16xf32>
      %1 = "xegpu.dpas"(%arg0, %arg1, %0) <{layout_a = #xegpu.layout<inst_data = [8, 16]>, layout_b = #xegpu.layout<inst_data = [16, 16]>, layout_cd = #xegpu.layout<inst_data = [8, 16]>}> : (vector<8x16xf16>, vector<16x16xf16>, vector<8x16xf32>) -> vector<8x16xf32>
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify dpas_reject_verify_3 {
            input: r#"func.func @dpas_3(%a : vector<8x8xf16>, %b: vector<16x16xf16>) {
  %1 = xegpu.dpas %a, %b : vector<8x8xf16>, vector<16x16xf16> -> vector<8x16xf32>
  return
}
"#,
            error: r#"'xegpu.dpas' op K-dimension mismatch: A has K=8 but B has K=16."#,
        }
        reject_verify dpas_reject_verify_4 {
            input: r#"func.func @dpas_5(%a : vector<8x16xf16>, %b: vector<16x8xf16>) {
  %1 = xegpu.dpas %a, %b : vector<8x16xf16>, vector<16x8xf16> -> vector<8x16xf32>
  return
}
"#,
            error: r#"'xegpu.dpas' op N-dimension mismatch: B has N=8 but result has N=16."#,
        }
    }
}
