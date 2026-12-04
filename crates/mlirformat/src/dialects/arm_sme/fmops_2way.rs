#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.fmops_2way`: Floating-point sum of 2 outer products and subtract
///
/// Equivalent to `fmopa_2way` but outer products are subtracted from
/// destination `result`.
///
/// Example: FP16 to FP32
/// ```mlir
/// %result = arm_sme.fmops_2way $lhs, $rhs : vector<[8]xf16>, vector<[8]xf16> into vector<[4]x[4]xf32>
/// ```
///
/// Example: BF16 to FP32
/// ```mlir
/// %result = arm_sme.fmops_2way $lhs, $rhs : vector<[8]xbf16>, vector<[8]xbf16> into vector<[4]x[4]xf32>
/// ```
///
/// Refer to
/// [fmopa_2way](#arm_smefmopa_2way-arm_smefmopa2wayop) for a detailed
/// description of 2-way outer products.
///
/// | Spec | Features |
/// | ---- | -------- |
/// | [FMOPS (widening, 2-way, FP16 to FP32)](https://developer.arm.com/documentation/ddi0602/2023-09/SME-Instructions/FMOPS--widening---Half-precision-floating-point-sum-of-outer-products-and-subtract-) | +sme |
/// | [BFMOPS (widening, 2-way, BF16 to FP32)](https://developer.arm.com/documentation/ddi0602/2023-09/SME-Instructions/BMOPS--Bitwise-exclusive-NOR-population-count-outer-product-and-subtract-) | +sme |
#[mlir::op(
    "arm_sme.fmops_2way",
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
pub struct FMops2WayOp<'a> {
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

impl<'a> crate::VerifyOp<'a> for FMops2WayOp<'a> {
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
        accept fmops_2way_accept_0 {
            input: r#"func.func @arm_sme_fmops_2way_f16f16_to_f32(%vecA: vector<[8]xf16>, %vecB: vector<[8]xf16>) -> vector<[4]x[4]xf32> {
  %result = arm_sme.fmops_2way %vecA, %vecB : vector<[8]xf16>, vector<[8]xf16> into vector<[4]x[4]xf32>
  return %result : vector<[4]x[4]xf32>
}
"#,
            custom: r#"module {
  func.func @arm_sme_fmops_2way_f16f16_to_f32(%arg0: vector<[8]xf16>, %arg1: vector<[8]xf16>) -> vector<[4]x[4]xf32> {
    %0 = arm_sme.fmops_2way %arg0, %arg1 : vector<[8]xf16>, vector<[8]xf16> into vector<[4]x[4]xf32>
    return %0 : vector<[4]x[4]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xf16>, vector<[8]xf16>) -> vector<[4]x[4]xf32>, sym_name = "arm_sme_fmops_2way_f16f16_to_f32"}> ({
  ^bb0(%arg0: vector<[8]xf16>, %arg1: vector<[8]xf16>):
    %0 = "arm_sme.fmops_2way"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>}> : (vector<[8]xf16>, vector<[8]xf16>) -> vector<[4]x[4]xf32>
    "func.return"(%0) : (vector<[4]x[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fmops_2way_accept_1 {
            input: r#"func.func @arm_sme_fmops_2way_bf16bf16_to_f32(%vecA: vector<[8]xbf16>, %vecB: vector<[8]xbf16>) -> vector<[4]x[4]xf32> {
  %result = arm_sme.fmops_2way %vecA, %vecB : vector<[8]xbf16>, vector<[8]xbf16> into vector<[4]x[4]xf32>
  return %result : vector<[4]x[4]xf32>
}
"#,
            custom: r#"module {
  func.func @arm_sme_fmops_2way_bf16bf16_to_f32(%arg0: vector<[8]xbf16>, %arg1: vector<[8]xbf16>) -> vector<[4]x[4]xf32> {
    %0 = arm_sme.fmops_2way %arg0, %arg1 : vector<[8]xbf16>, vector<[8]xbf16> into vector<[4]x[4]xf32>
    return %0 : vector<[4]x[4]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xbf16>, vector<[8]xbf16>) -> vector<[4]x[4]xf32>, sym_name = "arm_sme_fmops_2way_bf16bf16_to_f32"}> ({
  ^bb0(%arg0: vector<[8]xbf16>, %arg1: vector<[8]xbf16>):
    %0 = "arm_sme.fmops_2way"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>}> : (vector<[8]xbf16>, vector<[8]xbf16>) -> vector<[4]x[4]xf32>
    "func.return"(%0) : (vector<[4]x[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify fmops_2way_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xf16>, vector<[8]xf16>) -> vector<[4]x[4]xf32>, sym_name = "arm_sme_fmops_2way_f16f16_to_f32"}> ({
  ^bb0(%arg0: vector<[8]xf16>, %arg1: vector<[8]xf16>):
    %0 = "arm_sme.fmops_2way"(%arg0, %arg1, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 1>}> : (vector<[8]xf16>, vector<[8]xf16>, vector<[8]xf16>) -> vector<[4]x[4]xf32>
    "func.return"(%0) : (vector<[4]x[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arm_sme.fmops_2way' op failed to verify that `result` and `acc` have the same type"#,
        }
        reject_verify fmops_2way_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xf16>, vector<[8]xf16>) -> vector<[4]x[4]xf32>, sym_name = "arm_sme_fmops_2way_f16f16_to_f32"}> ({
  ^bb0(%arg0: vector<[8]xf16>, %arg1: vector<[8]xf16>):
    %0 = "arm_sme.fmops_2way"(%arg0, %arg1, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0>}> : (vector<[8]xf16>, vector<[8]xf16>, vector<[8]xf16>) -> vector<[4]x[4]xf32>
    "func.return"(%0) : (vector<[4]x[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arm_sme.fmops_2way' op failed to verify that lhsMask has i1 element type and same shape as lhs"#,
        }
        reject_verify fmops_2way_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xf16>, vector<[8]xf16>) -> vector<[4]x[4]xf32>, sym_name = "arm_sme_fmops_2way_f16f16_to_f32"}> ({
  ^bb0(%arg0: vector<[8]xf16>, %arg1: vector<[8]xf16>):
    %0 = "arm_sme.fmops_2way"(%arg0, %arg1, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0, 1, 0>}> : (vector<[8]xf16>, vector<[8]xf16>, vector<[8]xf16>) -> vector<[4]x[4]xf32>
    "func.return"(%0) : (vector<[4]x[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arm_sme.fmops_2way' op failed to verify that rhsMask has i1 element type and same shape as rhs"#,
        }
    }
}
