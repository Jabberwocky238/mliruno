#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.fmopa_2way`: Floating-point sum of 2 outer products and accumulate
///
/// This operation represents a sum of 2 widened outer products. It takes 2 1-D
/// scalable vectors as input and a 2-D scalable vector (ZA tile) as output.
///
/// For example (fp16 to fp32):
///
/// ```mlir
/// %result = arm_sme.fmopa_2way %lhs, %rhs :
///   vector<[8]xf16>, vector<[8]xf16> into vector<[4]x[4]xf32>
/// ```
///
/// The `lhs` encodes a matrix of shape SVLSx2 and the `rhs` a matrix of
/// 2xSVLS, where SVLS (spec [1], section B2.1) is the number of 32-bit
/// elements in a vector of SVL bits. To illustrate, below is a breakdown of
/// this operation for fp16 to fp32, SVL=128 (i.e., vscale=1):
///
/// ```text
///                       LHS                          RHS
///            [A0 A1 A2 A3 A4 A5 A6 A7]    [B0 B1 B2 B3 B4 B5 B6 B7]
///
/// ----------------------------------------------------------------------------
///
///                               implicit layout
///
///                           [A0 A1]    |
///                           [A2 A3]    |    [B0 B2 B4 B6]
///                           [A4 A5]    |    [B1 B3 B5 B7]
///                           [A6 A7]    |
///
/// ----------------------------------------------------------------------------
///
///                               2 outer products
///
///                   Acol0 ⊗ Brow0      |           Acol1 ⊗ Brow1
///                   -------------      |           -------------
///                                      |
///               [B0 B2 B4 B6]          |       [B1 B3 B5 B7]
///                                      |
///          [A0  [A0B0 A0B2 A0B4 A0B6]  |  [A1  [A1B1 A1B3 A1B5 A1B7]
///           A2  [A2B0 A2B2 A2B4 A2B6]  |   A3  [A3B1 A3B3 A3B5 A3B7]
///           A4  [A4B0 A4B2 A4B4 A4B6]  |   A5  [A5B1 A5B3 A5B5 A5B7]
///           A6] [A6B0 A6B2 A6B4 A6B6]  |   A7] [A7B1 A7B3 A7B5 A7B7]
///                                      |
///
/// ----------------------------------------------------------------------------
///
///                           sum of 2 outer products
///
///                        Acol0 ⊗ Brow0 + Acol1 ⊗ Brow1
///
///              [A0B0 + A1B1 A0B2 + A1B3 A0B4 + A1B5 A0B6 + A1B7]
///              [A2B0 + A3B1 A2B2 + A3B3 A2B4 + A3B5 A2B6 + A3B7]
///              [A4B0 + A5B1 A4B2 + A5B3 A4B4 + A5B5 A4B6 + A5B7]
///              [A6B0 + A7B1 A6B2 + A7B3 A6B4 + A7B5 A6B6 + A7B7]
///
/// ----------------------------------------------------------------------------
/// ```
///
/// This operation enables the folding of 2 outer products chained via the
/// accumulator into a single outer product.
///
/// For example:
///
/// ```mlir
/// %a0_ext = arith.extf %a0 : vector<[4]xf16> to vector<[4]xf32>
/// %b0_ext = arith.extf %b0 : vector<[4]xf16> to vector<[4]xf32>
/// %a1_ext = arith.extf %a1 : vector<[4]xf16> to vector<[4]xf32>
/// %b1_ext = arith.extf %b1 : vector<[4]xf16> to vector<[4]xf32>
///
/// %0 = arm_sme.outerproduct %a0_ext, %b0_ext : vector<[4]xf32>, vector<[4]xf32>
/// %1 = arm_sme.outerproduct %a1_ext, %b1_ext acc(%0) : vector<[4]xf32>, vector<[4]xf32>
/// ```
///
/// The 2 outer products in the example above can be fused into a single outer
/// product as follows:
///
/// ```mlir
/// %a_packed = vector.interleave %a0, %a1 : vector<[4]xf16> -> vector<[8]xf16>
/// %b_packed = vector.interleave %b0, %b1 : vector<[4]xf16> -> vector<[8]xf16>
/// %0 = arm_sme.fmopa_2way %a_packed, %b_packed : vector<[8]xf16>, vector<[8]xf16> into vector<[4]x[4]xf32>
/// ```
///
/// This is implemented in the `-arm-sme-outer-product-fusion` pass.
///
/// Example: FP16 to FP32
/// ```mlir
/// %result = arm_sme.fmopa_2way $lhs, $rhs : vector<[8]xf16>, vector<[8]xf16> into vector<[4]x[4]xf32>
/// ```
///
/// Example: BF16 to FP32
/// ```mlir
/// %result = arm_sme.fmopa_2way $lhs, $rhs : vector<[8]xbf16>, vector<[8]xbf16> into vector<[4]x[4]xf32>
/// ```
///
/// | Spec | Features |
/// | ---- | -------- |
/// | [FMOPA (widening, 2-way, FP16 to FP32)](https://developer.arm.com/documentation/ddi0602/2023-09/SME-Instructions/FMOPA--widening--2-way--FP16-to-FP32---Half-precision-floating-point-sum-of-outer-products-and-accumulate-) | +sme |
/// | [BFMOPA (widening, 2-way, BF16 to FP32)](https://developer.arm.com/documentation/ddi0602/2023-09/SME-Instructions/BFMOPA--widening---BFloat16-sum-of-outer-products-and-accumulate-) | +sme |
///
/// [1] https://developer.arm.com/documentation/ddi0616
#[mlir::op(
    "arm_sme.fmopa_2way",
    verifier,
    format = "$lhs `,` $rhs oilist(`acc` `` `(` $acc `)` | `masks` `` `(` $lhsMask `,` $rhsMask `)`) attr-dict `:` type($lhs) `,` type($rhs) `into` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        AttrSizedOperandSegments,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "lhs" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::BF16)
            ])),
            Tp::NumElements(
                Cmp::Eq,
                8
            )
        ]),
        "rhs" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "lhsMask" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "rhsMask" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "acc" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Rank(
                Cmp::Eq,
                2
            ),
            Tp::AllScalable,
            Tp::Shape(&[
                4,
                4
            ]),
            Tp::Elem(&Tp::Float(FloatKind::F32))
        ])
    ),
    matches(
        "all of {lhs, rhs} have same type" = Same(
            What::Type,
            &[
                "lhs",
                "rhs"
            ]
        ),
        "lhsMask has i1 element type and same shape as lhs" = With(
            "lhs",
            "lhsMask",
            Xf::I1Shape
        ),
        "rhsMask has i1 element type and same shape as rhs" = With(
            "rhs",
            "rhsMask",
            Xf::I1Shape
        ),
        "`result` and `acc` have the same type" = With(
            "result",
            "acc",
            Xf::Same
        )
    )
)]
pub struct FMopa2WayOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(lhs_ty)]
    pub rhs: ValueId,
    #[slot(lhs_mask_ty, name = "lhsMask")]
    pub lhs_mask: Vec<ValueId>,
    #[slot(rhs_mask_ty, name = "rhsMask")]
    pub rhs_mask: Vec<ValueId>,
    #[slot(result)]
    pub acc: Vec<ValueId>,
    pub lhs_ty: Type<'a>,
    #[dtype(i1 = lhs_ty)]
    pub lhs_mask_ty: Vec<Type<'a>>,
    #[dtype(i1 = lhs_ty)]
    pub rhs_mask_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for FMopa2WayOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            // lhs, rhs, lhsMask, rhsMask, acc
            let sizes: alloc::vec::Vec<usize> = (0..ssa.spec(op).operands.len()).map(|k| ssa.operand_group(op, k).len()).collect();
            if sizes.len() == 5 && (sizes[2] == 0) != (sizes[3] == 0) {
                return Err("failed to verify that both `lhsMask` and `rhsMask` should be provided or neither".into());
            }
            let width = |v: Option<&mlircontext::ValueId>| v.and_then(|v| ssa.value_type(*v).element_type().bit_width());
            if let (Some(tile), Some(lhs)) = (width(ssa.results(op).first()), width(ssa.operands(op).first()))
                && tile != lhs * 2
            {
                return Err("failed to verify that tile element size equals input element size * 2".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept fmopa_2way_accept_0 {
            input: r#"func.func @arm_sme_fmopa_2way_f16f16_to_f32(%vecA: vector<[8]xf16>, %vecB: vector<[8]xf16>) -> vector<[4]x[4]xf32> {
  %result = arm_sme.fmopa_2way %vecA, %vecB : vector<[8]xf16>, vector<[8]xf16> into vector<[4]x[4]xf32>
  return %result : vector<[4]x[4]xf32>
}
"#,
            custom: r#"module {
  func.func @arm_sme_fmopa_2way_f16f16_to_f32(%arg0: vector<[8]xf16>, %arg1: vector<[8]xf16>) -> vector<[4]x[4]xf32> {
    %0 = arm_sme.fmopa_2way %arg0, %arg1 : vector<[8]xf16>, vector<[8]xf16> into vector<[4]x[4]xf32>
    return %0 : vector<[4]x[4]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xf16>, vector<[8]xf16>) -> vector<[4]x[4]xf32>, sym_name = "arm_sme_fmopa_2way_f16f16_to_f32"}> ({
  ^bb0(%arg0: vector<[8]xf16>, %arg1: vector<[8]xf16>):
    %0 = "arm_sme.fmopa_2way"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>}> : (vector<[8]xf16>, vector<[8]xf16>) -> vector<[4]x[4]xf32>
    "func.return"(%0) : (vector<[4]x[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fmopa_2way_accept_1 {
            input: r#"func.func @arm_sme_fmopa_2way_bf16bf16_to_f32(%vecA: vector<[8]xbf16>, %vecB: vector<[8]xbf16>) -> vector<[4]x[4]xf32> {
  %result = arm_sme.fmopa_2way %vecA, %vecB : vector<[8]xbf16>, vector<[8]xbf16> into vector<[4]x[4]xf32>
  return %result : vector<[4]x[4]xf32>
}
"#,
            custom: r#"module {
  func.func @arm_sme_fmopa_2way_bf16bf16_to_f32(%arg0: vector<[8]xbf16>, %arg1: vector<[8]xbf16>) -> vector<[4]x[4]xf32> {
    %0 = arm_sme.fmopa_2way %arg0, %arg1 : vector<[8]xbf16>, vector<[8]xbf16> into vector<[4]x[4]xf32>
    return %0 : vector<[4]x[4]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xbf16>, vector<[8]xbf16>) -> vector<[4]x[4]xf32>, sym_name = "arm_sme_fmopa_2way_bf16bf16_to_f32"}> ({
  ^bb0(%arg0: vector<[8]xbf16>, %arg1: vector<[8]xbf16>):
    %0 = "arm_sme.fmopa_2way"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>}> : (vector<[8]xbf16>, vector<[8]xbf16>) -> vector<[4]x[4]xf32>
    "func.return"(%0) : (vector<[4]x[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fmopa_2way_accept_2 {
            input: r#"func.func @arm_sme_fmopa_2way_with_acc(%vecA: vector<[8]xf16>, %vecB: vector<[8]xf16>, %acc : vector<[4]x[4]xf32>) -> vector<[4]x[4]xf32> {
  %result = arm_sme.fmopa_2way %vecA, %vecB acc(%acc) : vector<[8]xf16>, vector<[8]xf16> into vector<[4]x[4]xf32>
  return %result : vector<[4]x[4]xf32>
}
"#,
            custom: r#"module {
  func.func @arm_sme_fmopa_2way_with_acc(%arg0: vector<[8]xf16>, %arg1: vector<[8]xf16>, %arg2: vector<[4]x[4]xf32>) -> vector<[4]x[4]xf32> {
    %0 = arm_sme.fmopa_2way %arg0, %arg1 acc(%arg2) : vector<[8]xf16>, vector<[8]xf16> into vector<[4]x[4]xf32>
    return %0 : vector<[4]x[4]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xf16>, vector<[8]xf16>, vector<[4]x[4]xf32>) -> vector<[4]x[4]xf32>, sym_name = "arm_sme_fmopa_2way_with_acc"}> ({
  ^bb0(%arg0: vector<[8]xf16>, %arg1: vector<[8]xf16>, %arg2: vector<[4]x[4]xf32>):
    %0 = "arm_sme.fmopa_2way"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 1>}> : (vector<[8]xf16>, vector<[8]xf16>, vector<[4]x[4]xf32>) -> vector<[4]x[4]xf32>
    "func.return"(%0) : (vector<[4]x[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify fmopa_2way_reject_verify_3 {
            input: r#"func.func @arm_sme_fmopa_2way__bad_rhs_vector_type(%vecA: vector<[8]xf16>, %vecB: vector<[4]xf32>) -> vector<[4]x[4]xf32>
{
  %0 = arm_sme.fmopa_2way %vecA, %vecB : vector<[8]xf16>, vector<[4]xf32> into vector<[4]x[4]xf32>
  return %0 : vector<[4]x[4]xf32>
}
"#,
            error: r#"'arm_sme.fmopa_2way' op failed to verify that all of {lhs, rhs} have same type"#,
        }
        reject_verify fmopa_2way_reject_verify_4 {
            input: r#"func.func @arm_sme_fmopa_2way__no_rhs_mask(%vecA: vector<[8]xf16>, %vecB: vector<[8]xf16>, %maskA : vector<[8]xi1>) -> vector<[4]x[4]xf32>
{
  %0 = arm_sme.fmopa_2way %vecA, %vecB masks(%maskA,) : vector<[8]xf16>, vector<[8]xf16> into vector<[4]x[4]xf32>
  return %0 : vector<[4]x[4]xf32>
}
"#,
            error: r#"'arm_sme.fmopa_2way' op failed to verify that both `lhsMask` and `rhsMask` should be provided or neither"#,
        }
        accept fmopa_2way_cover_0 {
            input: r#"func.func @arm_sme_fmopa_2way_with_masking(%vecA: vector<[8]xf16>, %vecB: vector<[8]xf16>, %maskA: vector<[8]xi1>, %maskB: vector<[8]xi1>) -> vector<[4]x[4]xf32> {
  %result = arm_sme.fmopa_2way %vecA, %vecB masks(%maskA, %maskB) : vector<[8]xf16>, vector<[8]xf16> into vector<[4]x[4]xf32>
  return %result : vector<[4]x[4]xf32>
}
"#,
            custom: r#"module {
  func.func @arm_sme_fmopa_2way_with_masking(%arg0: vector<[8]xf16>, %arg1: vector<[8]xf16>, %arg2: vector<[8]xi1>, %arg3: vector<[8]xi1>) -> vector<[4]x[4]xf32> {
    %0 = arm_sme.fmopa_2way %arg0, %arg1 masks(%arg2, %arg3) : vector<[8]xf16>, vector<[8]xf16> into vector<[4]x[4]xf32>
    return %0 : vector<[4]x[4]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xf16>, vector<[8]xf16>, vector<[8]xi1>, vector<[8]xi1>) -> vector<[4]x[4]xf32>, sym_name = "arm_sme_fmopa_2way_with_masking"}> ({
  ^bb0(%arg0: vector<[8]xf16>, %arg1: vector<[8]xf16>, %arg2: vector<[8]xi1>, %arg3: vector<[8]xi1>):
    %0 = "arm_sme.fmopa_2way"(%arg0, %arg1, %arg2, %arg3) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 0>}> : (vector<[8]xf16>, vector<[8]xf16>, vector<[8]xi1>, vector<[8]xi1>) -> vector<[4]x[4]xf32>
    "func.return"(%0) : (vector<[4]x[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
