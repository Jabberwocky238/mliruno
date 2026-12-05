#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.dpas_mx`: It performs scaled mma computation
///
/// DPAS MX performs matrix multiplication on matrix A and Matrix B
/// of low precision data type. A is of size`mxk`
/// size, B is of size `kxn`, and accumulate on matrix C of size `mxn` to the same size
/// matrix.
///
/// The operands can be 2D, 3D, or 4D vectors. When the vectors have more than 2
/// dimensions, the leading dimensions are treated as **batch dimensions** that
/// must match across all operands (a, b, acc, result, scale_a, scale_b). The batch
/// dimensions represent independent matrix multiplications that are executed in
/// parallel. For example:
/// - 2D: `A: vector<8x32xf8E5M2>`, `B: vector<32x16xf8E5M2>` -> `C: vector<8x16xbf16>`
/// - 3D: `A: vector<4x8x32xf8E5M2>`, `B: vector<4x32x16xf8E5M2>` -> `C: vector<4x8x16xbf16>`
///   (4 independent 8x16 scaled matrix multiplications)
/// - 4D: `A: vector<2x4x8x32xf8E5M2>`, `B: vector<2x4x32x16xf8E5M2>` -> `C: vector<2x4x8x16xbf16>`
///   (2x4=8 independent 8x16 scaled matrix multiplications)
///
/// The last 2 dimensions are always the core matrix multiplication dimensions
/// (M, K for a; K, N for b; M, N for result). The scale vectors also follow the
/// same batch dimension structure.
///
/// In lane level code, each lane from a subgroup holds a data fragment for A, B, Acc and the result,
/// which are represented as 1D vectors.
///
/// This operation serves as an anchor through which users assign a layout attribute
/// to govern computation distribution.
///
/// Arguments:
///
/// - `a`: A vector value representing the left-hand-side matrix tile (A) participating in the
///   matrix multiply. Can be 1D, 2D, 3D, or 4D where leading dimensions are batch dimensions.
///
/// - `b`: A vector value representing the right-hand-side matrix tile (B). Can be 1D, 2D, 3D, or 4D
///   where leading dimensions are batch dimensions.
///
/// - `acc`: A vector value representing the accumulator matrix tile (C). The
///   result is computed as `a * b + acc`. Must have the same batch dimensions as a and b.
///
/// - `scale_a`: A floating point vector/scalar value used to scale `a` for
///   matrix multiplication. When a vector, must have matching batch dimensions.
///
/// - `scale_b`: A floating point vector/scalar value used to scale `b` for
///   matrix multiplication. When a vector, must have matching batch dimensions.
///
/// - `layout_a`, `layout_b`, `layout_cd`: [optional] Attributes that identify this
///   operation as anchor for operands A, B, and the accumulator/result, enabling users to assign layouts
///   that govern distribution at the subgroup and/or lane level. Only valid at workgroup and subgroup
///   level.
#[mlir::op(
    "xegpu.dpas_mx",
    verifier,
    format = "$a `,` $b (`,` $acc^)? (`scale_a` `=` $scale_a^)? (`scale_b` `=` $scale_b^)? attr-dict `:` functional-type($a $b $acc $scale_a $scale_b, $result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        AttrSizedOperandSegments,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::Vector]),
    types(
        "a" = Tp::And(&[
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
        "b" = Tp::And(&[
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
        "scale_a" = Tp::Or(&[
            Tp::Float(FloatKind::F8E8M0FNU),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Float(FloatKind::F8E8M0FNU)),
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
        ]),
        "scale_b" = Tp::Or(&[
            Tp::Float(FloatKind::F8E8M0FNU),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Float(FloatKind::F8E8M0FNU)),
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
    )
)]
pub struct DpasMxOp<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(acc_ty)]
    pub acc: Vec<ValueId>,
    #[slot(scale_a_ty)]
    pub scale_a: Vec<ValueId>,
    #[slot(scale_b_ty)]
    pub scale_b: Vec<ValueId>,
    pub layout_a: Option<Attribute<'a>>,
    pub layout_b: Option<Attribute<'a>>,
    pub layout_cd: Option<Attribute<'a>>,
    pub layout_a_scale: Option<Attribute<'a>>,
    pub layout_b_scale: Option<Attribute<'a>>,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    pub acc_ty: Vec<Type<'a>>,
    pub scale_a_ty: Vec<Type<'a>>,
    pub scale_b_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for DpasMxOp<'a> {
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
        accept dpas_mx_accept_0 {
            input: r#"gpu.module @dpas_mx_no_acc [#xevm.target<chip = "cri">] {
  gpu.func @dpas_mx_no_acc(%a: vector<32xf4E2M1FN>, %b: vector<64xf4E2M1FN>,
                         %scale_a: vector<2xf8E8M0FNU>, %scale_b: vector<2xf8E8M0FNU>) kernel {
    %res = xegpu.dpas_mx %a, %b scale_a = %scale_a scale_b = %scale_b :
        (vector<32xf4E2M1FN>, vector<64xf4E2M1FN>, vector<2xf8E8M0FNU>, vector<2xf8E8M0FNU>) -> vector<8xf32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @dpas_mx_no_acc [#xevm.target<chip = "cri">] {
    gpu.func @dpas_mx_no_acc(%arg0: vector<32xf4E2M1FN>, %arg1: vector<64xf4E2M1FN>, %arg2: vector<2xf8E8M0FNU>, %arg3: vector<2xf8E8M0FNU>) kernel {
      %0 = xegpu.dpas_mx %arg0, %arg1 scale_a = %arg2 scale_b = %arg3 : (vector<32xf4E2M1FN>, vector<64xf4E2M1FN>, vector<2xf8E8M0FNU>, vector<2xf8E8M0FNU>) -> vector<8xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "dpas_mx_no_acc", targets = [#xevm.target<chip = "cri">]}> ({
    "gpu.func"() <{function_type = (vector<32xf4E2M1FN>, vector<64xf4E2M1FN>, vector<2xf8E8M0FNU>, vector<2xf8E8M0FNU>) -> (), kernel}> ({
    ^bb0(%arg0: vector<32xf4E2M1FN>, %arg1: vector<64xf4E2M1FN>, %arg2: vector<2xf8E8M0FNU>, %arg3: vector<2xf8E8M0FNU>):
      %0 = "xegpu.dpas_mx"(%arg0, %arg1, %arg2, %arg3) <{operandSegmentSizes = array<i32: 1, 1, 0, 1, 1>}> : (vector<32xf4E2M1FN>, vector<64xf4E2M1FN>, vector<2xf8E8M0FNU>, vector<2xf8E8M0FNU>) -> vector<8xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "dpas_mx_no_acc"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dpas_mx_accept_1 {
            input: r#"gpu.module @dpas_mx_bf8 [#xevm.target<chip = "cri">] {
  gpu.func @dpas_mx_bf8(%a: vector<16xf8E5M2>, %b: vector<32xf8E5M2>, %acc: vector<8xf32>,
                         %scale_a: vector<1xf8E8M0FNU>, %scale_b: vector<1xf8E8M0FNU>) kernel {
    %res = xegpu.dpas_mx %a, %b, %acc scale_a = %scale_a scale_b = %scale_b :
        (vector<16xf8E5M2>, vector<32xf8E5M2>, vector<8xf32>, vector<1xf8E8M0FNU>, vector<1xf8E8M0FNU>) -> vector<8xf32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @dpas_mx_bf8 [#xevm.target<chip = "cri">] {
    gpu.func @dpas_mx_bf8(%arg0: vector<16xf8E5M2>, %arg1: vector<32xf8E5M2>, %arg2: vector<8xf32>, %arg3: vector<1xf8E8M0FNU>, %arg4: vector<1xf8E8M0FNU>) kernel {
      %0 = xegpu.dpas_mx %arg0, %arg1, %arg2 scale_a = %arg3 scale_b = %arg4 : (vector<16xf8E5M2>, vector<32xf8E5M2>, vector<8xf32>, vector<1xf8E8M0FNU>, vector<1xf8E8M0FNU>) -> vector<8xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "dpas_mx_bf8", targets = [#xevm.target<chip = "cri">]}> ({
    "gpu.func"() <{function_type = (vector<16xf8E5M2>, vector<32xf8E5M2>, vector<8xf32>, vector<1xf8E8M0FNU>, vector<1xf8E8M0FNU>) -> (), kernel}> ({
    ^bb0(%arg0: vector<16xf8E5M2>, %arg1: vector<32xf8E5M2>, %arg2: vector<8xf32>, %arg3: vector<1xf8E8M0FNU>, %arg4: vector<1xf8E8M0FNU>):
      %0 = "xegpu.dpas_mx"(%arg0, %arg1, %arg2, %arg3, %arg4) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 1>}> : (vector<16xf8E5M2>, vector<32xf8E5M2>, vector<8xf32>, vector<1xf8E8M0FNU>, vector<1xf8E8M0FNU>) -> vector<8xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "dpas_mx_bf8"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dpas_mx_accept_2 {
            input: r#"gpu.module @dpas_mx_f8 [#xevm.target<chip = "cri">] {
  gpu.func @dpas_mx_f8(%a: vector<16xf8E4M3FN>, %b: vector<32xf8E4M3FN>, %acc: vector<8xf32>,
                         %scale_a: vector<1xf8E8M0FNU>, %scale_b: vector<1xf8E8M0FNU>) kernel {
    %res = xegpu.dpas_mx %a, %b, %acc scale_a = %scale_a scale_b = %scale_b :
        (vector<16xf8E4M3FN>, vector<32xf8E4M3FN>, vector<8xf32>, vector<1xf8E8M0FNU>, vector<1xf8E8M0FNU>) -> vector<8xf32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @dpas_mx_f8 [#xevm.target<chip = "cri">] {
    gpu.func @dpas_mx_f8(%arg0: vector<16xf8E4M3FN>, %arg1: vector<32xf8E4M3FN>, %arg2: vector<8xf32>, %arg3: vector<1xf8E8M0FNU>, %arg4: vector<1xf8E8M0FNU>) kernel {
      %0 = xegpu.dpas_mx %arg0, %arg1, %arg2 scale_a = %arg3 scale_b = %arg4 : (vector<16xf8E4M3FN>, vector<32xf8E4M3FN>, vector<8xf32>, vector<1xf8E8M0FNU>, vector<1xf8E8M0FNU>) -> vector<8xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "dpas_mx_f8", targets = [#xevm.target<chip = "cri">]}> ({
    "gpu.func"() <{function_type = (vector<16xf8E4M3FN>, vector<32xf8E4M3FN>, vector<8xf32>, vector<1xf8E8M0FNU>, vector<1xf8E8M0FNU>) -> (), kernel}> ({
    ^bb0(%arg0: vector<16xf8E4M3FN>, %arg1: vector<32xf8E4M3FN>, %arg2: vector<8xf32>, %arg3: vector<1xf8E8M0FNU>, %arg4: vector<1xf8E8M0FNU>):
      %0 = "xegpu.dpas_mx"(%arg0, %arg1, %arg2, %arg3, %arg4) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 1>}> : (vector<16xf8E4M3FN>, vector<32xf8E4M3FN>, vector<8xf32>, vector<1xf8E8M0FNU>, vector<1xf8E8M0FNU>) -> vector<8xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "dpas_mx_f8"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify dpas_mx_reject_verify_3 {
            input: r#"func.func @dpas_mx_b_not_2d(%a : vector<8x16xf8E5M2>, %b: vector<256xf8E5M2>) {
  %1 = xegpu.dpas_mx %a, %b : (vector<8x16xf8E5M2>, vector<256xf8E5M2>) -> vector<8x16xf32>
  return
}
"#,
            error: r#"'xegpu.dpas_mx' op B operand must be at least a 2D vector."#,
        }
        reject_verify dpas_mx_reject_verify_4 {
            input: r#"func.func @dpas_mx_a_not_2d(%a : vector<128xf8E5M2>, %b: vector<16x16xf8E5M2>) {
  %1 = xegpu.dpas_mx %a, %b : (vector<128xf8E5M2>, vector<16x16xf8E5M2>) -> vector<8x16xf32>
  return
}
"#,
            error: r#"'xegpu.dpas_mx' op A operand must be at least a 2D vector."#,
        }
        accept dpas_mx_cover_0 {
            input: r#"// completeDpasMxLaneLayoutFromInstData: user supplies only inst_data on A/B/C-D;
// lane info completed from shapes and scale layouts re-derived via
// createScaleLayout. Matches the dpas_mx_f8e5m2 default-path result.
gpu.module @test {
func.func @complete_dpas_mx_inst_data(%arg0: vector<16x1024xf8E5M2>, %arg1: vector<1024x32xf8E5M2>,
    %arg2: vector<16x32xf8E8M0FNU>, %arg3: vector<32x32xf8E8M0FNU>) {
  %cst = arith.constant dense<0.000000e+00> : vector<16x32xbf16>
  %0 = xegpu.dpas_mx %arg0, %arg1, %cst scale_a = %arg2 scale_b = %arg3 {
      layout_a = #xegpu.layout<inst_data = [8, 32]>,
      layout_a_scale = #xegpu.layout<inst_data = [8, 1]>,
      layout_b = #xegpu.layout<inst_data = [32, 16]>,
      layout_b_scale = #xegpu.layout<inst_data = [1, 16]>,
      layout_cd = #xegpu.layout<inst_data = [8, 16]>}
      : (vector<16x1024xf8E5M2>, vector<1024x32xf8E5M2>, vector<16x32xbf16>, vector<16x32xf8E8M0FNU>, vector<32x32xf8E8M0FNU>) -> vector<16x32xbf16>
  return
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    func.func @complete_dpas_mx_inst_data(%arg0: vector<16x1024xf8E5M2>, %arg1: vector<1024x32xf8E5M2>, %arg2: vector<16x32xf8E8M0FNU>, %arg3: vector<32x32xf8E8M0FNU>) {
      %cst = arith.constant dense<0.000000e+00> : vector<16x32xbf16>
      %0 = xegpu.dpas_mx %arg0, %arg1, %cst scale_a = %arg2 scale_b = %arg3 {layout_a = #xegpu.layout<inst_data = [8, 32]>, layout_a_scale = #xegpu.layout<inst_data = [8, 1]>, layout_b = #xegpu.layout<inst_data = [32, 16]>, layout_b_scale = #xegpu.layout<inst_data = [1, 16]>, layout_cd = #xegpu.layout<inst_data = [8, 16]>} : (vector<16x1024xf8E5M2>, vector<1024x32xf8E5M2>, vector<16x32xbf16>, vector<16x32xf8E8M0FNU>, vector<32x32xf8E8M0FNU>) -> vector<16x32xbf16>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (vector<16x1024xf8E5M2>, vector<1024x32xf8E5M2>, vector<16x32xf8E8M0FNU>, vector<32x32xf8E8M0FNU>) -> (), sym_name = "complete_dpas_mx_inst_data"}> ({
    ^bb0(%arg0: vector<16x1024xf8E5M2>, %arg1: vector<1024x32xf8E5M2>, %arg2: vector<16x32xf8E8M0FNU>, %arg3: vector<32x32xf8E8M0FNU>):
      %0 = "arith.constant"() <{value = dense<0.000000e+00> : vector<16x32xbf16>}> : () -> vector<16x32xbf16>
      %1 = "xegpu.dpas_mx"(%arg0, %arg1, %0, %arg2, %arg3) <{layout_a = #xegpu.layout<inst_data = [8, 32]>, layout_a_scale = #xegpu.layout<inst_data = [8, 1]>, layout_b = #xegpu.layout<inst_data = [32, 16]>, layout_b_scale = #xegpu.layout<inst_data = [1, 16]>, layout_cd = #xegpu.layout<inst_data = [8, 16]>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1>}> : (vector<16x1024xf8E5M2>, vector<1024x32xf8E5M2>, vector<16x32xbf16>, vector<16x32xf8E8M0FNU>, vector<32x32xf8E8M0FNU>) -> vector<16x32xbf16>
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dpas_mx_cover_1 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "dpas_mx_no_acc", targets = [#xevm.target<chip = "cri">]}> ({
    "gpu.func"() <{function_type = (vector<32xf4E2M1FN>, vector<64xf4E2M1FN>, vector<2xf8E8M0FNU>, vector<2xf8E8M0FNU>) -> (), kernel}> ({
    ^bb0(%arg0: vector<32xf4E2M1FN>, %arg1: vector<64xf4E2M1FN>, %arg2: vector<2xf8E8M0FNU>, %arg3: vector<2xf8E8M0FNU>):
      %0 = "xegpu.dpas_mx"(%arg0, %arg1, %arg3) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 1>}> : (vector<32xf4E2M1FN>, vector<64xf4E2M1FN>, vector<2xf8E8M0FNU>) -> vector<8xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "dpas_mx_no_acc"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  gpu.module @dpas_mx_no_acc [#xevm.target<chip = "cri">] {
    gpu.func @dpas_mx_no_acc(%arg0: vector<32xf4E2M1FN>, %arg1: vector<64xf4E2M1FN>, %arg2: vector<2xf8E8M0FNU>, %arg3: vector<2xf8E8M0FNU>) kernel {
      %0 = xegpu.dpas_mx %arg0, %arg1 scale_b = %arg3 : (vector<32xf4E2M1FN>, vector<64xf4E2M1FN>, vector<2xf8E8M0FNU>) -> vector<8xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "dpas_mx_no_acc", targets = [#xevm.target<chip = "cri">]}> ({
    "gpu.func"() <{function_type = (vector<32xf4E2M1FN>, vector<64xf4E2M1FN>, vector<2xf8E8M0FNU>, vector<2xf8E8M0FNU>) -> (), kernel}> ({
    ^bb0(%arg0: vector<32xf4E2M1FN>, %arg1: vector<64xf4E2M1FN>, %arg2: vector<2xf8E8M0FNU>, %arg3: vector<2xf8E8M0FNU>):
      %0 = "xegpu.dpas_mx"(%arg0, %arg1, %arg3) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 1>}> : (vector<32xf4E2M1FN>, vector<64xf4E2M1FN>, vector<2xf8E8M0FNU>) -> vector<8xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "dpas_mx_no_acc"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dpas_mx_cover_2 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "dpas_mx_no_acc", targets = [#xevm.target<chip = "cri">]}> ({
    "gpu.func"() <{function_type = (vector<32xf4E2M1FN>, vector<64xf4E2M1FN>, vector<2xf8E8M0FNU>, vector<2xf8E8M0FNU>) -> (), kernel}> ({
    ^bb0(%arg0: vector<32xf4E2M1FN>, %arg1: vector<64xf4E2M1FN>, %arg2: vector<2xf8E8M0FNU>, %arg3: vector<2xf8E8M0FNU>):
      %0 = "xegpu.dpas_mx"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 0, 1, 0>}> : (vector<32xf4E2M1FN>, vector<64xf4E2M1FN>, vector<2xf8E8M0FNU>) -> vector<8xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "dpas_mx_no_acc"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  gpu.module @dpas_mx_no_acc [#xevm.target<chip = "cri">] {
    gpu.func @dpas_mx_no_acc(%arg0: vector<32xf4E2M1FN>, %arg1: vector<64xf4E2M1FN>, %arg2: vector<2xf8E8M0FNU>, %arg3: vector<2xf8E8M0FNU>) kernel {
      %0 = xegpu.dpas_mx %arg0, %arg1 scale_a = %arg2 : (vector<32xf4E2M1FN>, vector<64xf4E2M1FN>, vector<2xf8E8M0FNU>) -> vector<8xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "dpas_mx_no_acc", targets = [#xevm.target<chip = "cri">]}> ({
    "gpu.func"() <{function_type = (vector<32xf4E2M1FN>, vector<64xf4E2M1FN>, vector<2xf8E8M0FNU>, vector<2xf8E8M0FNU>) -> (), kernel}> ({
    ^bb0(%arg0: vector<32xf4E2M1FN>, %arg1: vector<64xf4E2M1FN>, %arg2: vector<2xf8E8M0FNU>, %arg3: vector<2xf8E8M0FNU>):
      %0 = "xegpu.dpas_mx"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 0, 1, 0>}> : (vector<32xf4E2M1FN>, vector<64xf4E2M1FN>, vector<2xf8E8M0FNU>) -> vector<8xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "dpas_mx_no_acc"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
