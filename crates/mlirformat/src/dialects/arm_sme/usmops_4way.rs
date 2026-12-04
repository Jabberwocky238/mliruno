#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.usmops_4way`: Unsigned by signed integer sum of 4 outer products and subtract
///
/// Example: I8 to I32
/// ```mlir
/// %result = arm_sme.usmops_4way $lhs, $rhs : vector<[16]xi8>, vector<[16]xi8> into vector<[4]x[4]xi32>
/// ```
///
/// Example: I16 to I64
/// ```mlir
/// %result = arm_sme.usmops_4way $lhs, $rhs : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
/// ```
///
/// Refer to [smopa_4way](#arm_smesmopa_4way-arm_smesmopa4wayop) for a
/// detailed description of 4-way outer products.
///
/// | Spec | Features |
/// | ---- | -------- |
/// | [USMOPS (4-way)](https://developer.arm.com/documentation/ddi0602/2023-09/SME-Instructions/USMOPS--Unsigned-by-signed-integer-sum-of-outer-products-and-subtract-) | +sme (32-bit), +sme-i16i64 (64-bit)|
#[mlir::op(
    "arm_sme.usmops_4way",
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
        "lhs" = Tp::Or(&[
            Tp::And(&[
                Tp::ScalableVector,
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                )),
                Tp::NumElements(
                    Cmp::Eq,
                    16
                )
            ]),
            Tp::And(&[
                Tp::ScalableVector,
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Int(
                    Some(16),
                    Some(Sign::Signless)
                )),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                )
            ])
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
        "result" = Tp::Or(&[
            Tp::And(&[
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
                Tp::Elem(&Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                ))
            ]),
            Tp::And(&[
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
                    2,
                    2
                ]),
                Tp::Elem(&Tp::Int(
                    Some(64),
                    Some(Sign::Signless)
                ))
            ])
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
pub struct UsMops4WayOp<'a> {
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

impl<'a> crate::VerifyOp<'a> for UsMops4WayOp<'a> {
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
                && tile != lhs * 4
            {
                return Err("failed to verify that tile element size equals input element size * 4".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept usmops_4way_accept_0 {
            input: r#"func.func @arm_sme_usmops_4way_i8i8_to_i32(%vecA: vector<[16]xi8>, %vecB: vector<[16]xi8>) -> vector<[4]x[4]xi32> {
  %reuslt = arm_sme.usmops_4way %vecA, %vecB : vector<[16]xi8>, vector<[16]xi8> into vector<[4]x[4]xi32>
  return %reuslt : vector<[4]x[4]xi32>
}
"#,
            custom: r#"module {
  func.func @arm_sme_usmops_4way_i8i8_to_i32(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>) -> vector<[4]x[4]xi32> {
    %0 = arm_sme.usmops_4way %arg0, %arg1 : vector<[16]xi8>, vector<[16]xi8> into vector<[4]x[4]xi32>
    return %0 : vector<[4]x[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]x[4]xi32>, sym_name = "arm_sme_usmops_4way_i8i8_to_i32"}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>):
    %0 = "arm_sme.usmops_4way"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>}> : (vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]x[4]xi32>
    "func.return"(%0) : (vector<[4]x[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept usmops_4way_accept_1 {
            input: r#"func.func @arm_sme_usmops_4way_i16i16_to_i64(%vecA: vector<[8]xi16>, %vecB: vector<[8]xi16>) -> vector<[2]x[2]xi64> {
  %reuslt = arm_sme.usmops_4way %vecA, %vecB : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
  return %reuslt : vector<[2]x[2]xi64>
}


func.func @arm_sme_copy_tile(%vec: vector<[4]x[4]xf32>) -> vector<[4]x[4]xf32> {
  %result = arm_sme.copy_tile %vec : vector<[4]x[4]xf32>
  return %result : vector<[4]x[4]xf32>
}
"#,
            custom: r#"module {
  func.func @arm_sme_usmops_4way_i16i16_to_i64(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>) -> vector<[2]x[2]xi64> {
    %0 = arm_sme.usmops_4way %arg0, %arg1 : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
    return %0 : vector<[2]x[2]xi64>
  }
  func.func @arm_sme_copy_tile(%arg0: vector<[4]x[4]xf32>) -> vector<[4]x[4]xf32> {
    %0 = arm_sme.copy_tile %arg0 : vector<[4]x[4]xf32>
    return %0 : vector<[4]x[4]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xi16>, vector<[8]xi16>) -> vector<[2]x[2]xi64>, sym_name = "arm_sme_usmops_4way_i16i16_to_i64"}> ({
  ^bb0(%arg1: vector<[8]xi16>, %arg2: vector<[8]xi16>):
    %1 = "arm_sme.usmops_4way"(%arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>}> : (vector<[8]xi16>, vector<[8]xi16>) -> vector<[2]x[2]xi64>
    "func.return"(%1) : (vector<[2]x[2]xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<[4]x[4]xf32>) -> vector<[4]x[4]xf32>, sym_name = "arm_sme_copy_tile"}> ({
  ^bb0(%arg0: vector<[4]x[4]xf32>):
    %0 = "arm_sme.copy_tile"(%arg0) : (vector<[4]x[4]xf32>) -> vector<[4]x[4]xf32>
    "func.return"(%0) : (vector<[4]x[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify usmops_4way_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]x[4]xi32>, sym_name = "arm_sme_usmops_4way_i8i8_to_i32"}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>):
    %0 = "arm_sme.usmops_4way"(%arg0, %arg1, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 1>}> : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]x[4]xi32>
    "func.return"(%0) : (vector<[4]x[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arm_sme.usmops_4way' op failed to verify that `result` and `acc` have the same type"#,
        }
        reject_verify usmops_4way_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]x[4]xi32>, sym_name = "arm_sme_usmops_4way_i8i8_to_i32"}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>):
    %0 = "arm_sme.usmops_4way"(%arg0, %arg1, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0>}> : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]x[4]xi32>
    "func.return"(%0) : (vector<[4]x[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arm_sme.usmops_4way' op failed to verify that lhsMask has i1 element type and same shape as lhs"#,
        }
        reject_verify usmops_4way_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]x[4]xi32>, sym_name = "arm_sme_usmops_4way_i8i8_to_i32"}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>):
    %0 = "arm_sme.usmops_4way"(%arg0, %arg1, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0, 1, 0>}> : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]x[4]xi32>
    "func.return"(%0) : (vector<[4]x[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arm_sme.usmops_4way' op failed to verify that rhsMask has i1 element type and same shape as rhs"#,
        }
    }
}
