#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.smopa_4way`: Signed integer sum of 4 outer products and accumulate
///
/// This operation represents a sum of 4 widened outer products. It takes 2 1-D
/// scalable vectors as input and a 2-D scalable vector (ZA tile) as output.
///
/// For example (i8 to i32):
///
/// ```mlir
/// %result = arm_sme.smopa_4way $lhs, $rhs :
///   vector<[16]xi8>, vector<[16]xi8> into vector<[4]x[4]xi32>
/// ```
///
/// The `lhs` encodes a matrix of shape SVLSx4 and the `rhs` a matrix of
/// 4xSVLS, where SVLS (spec [1], section B2.1) is the number of 32-bit
/// elements in a vector of SVL bits. To illustrate, below is a breakdown of
/// this operation for i8 to i32, SVL=128 (i.e., vscale=1):
///
/// ```text
///                                     LHS
///           [A0 A1 A2 A3 A4 A5 A6 A7 A8 A9 A10 A11 A12 A15 A14 A15]
///
///                                     RHS
///           [B0 B1 B2 B3 B4 B5 B6 B7 B8 B9 B10 B11 B12 B13 B14 B15]
///
/// ----------------------------------------------------------------------------
///
///                               implicit layout
///
///                 [A0   A1  A2  A3]    |    [B0 B4  B8 B12]
///                 [A4   A5  A6  A7]    |    [B1 B5  B9 B13]
///                 [A8   A9 A10 A11]    |    [B2 B6 B10 B14]
///                 [A12 A13 A14 A15]    |    [B3 B7 B11 B15]
///
/// ----------------------------------------------------------------------------
///
///                               4 outer products
///
///              Acol0 ⊗ Brow0           |            Acol1 ⊗ Brow1
///              -------------           |            -------------
///                                      |
///          [B0 B4 B8 B12]              |        [B1 B5 B9 B13]
///                                      |
///    [A0   [ A0B0  A0B4  A0B8  A0B12]  |  [A1   [ A1B1  A1B5  A1B9  A1B13]
///     A4   [ A4B0  A4B4  A4B8  A4B12]  |   A5   [ A5B1  A5B5  A5B9  A5B13]
///     A8   [ A8B0  A8B4  A8B8  A8B12]  |   A9   [ A9B1  A9B5  A9B9  A9B13]
///     A12] [A12B0 A12B4 A12B8 A12B12]  |   A13] [A13B1 A13B5 A13B9 A13B13]
///                                      |
///              Acol2 ⊗ Brow2           |            Acol3 ⊗ Brow3
///              -------------           |            -------------
///                                      |
///          [B2, B6, B10, B14]          |        [B3 B7 B11 B15]
///                                      |
///    [A2   [ A2B2  A2B6  A2B10  A2B14] |  [A3   [ A3B3  A3B7  A3B11  A3B15]
///     A6   [ A6B2  A6B6  A6B10  A6B14] |   A7   [ A7B3  A7B7  A7B11  A7B15]
///     A10  [A10B2 A10B6 A10B10 A10B14] |   A11  [A11B3 A11B7 A11B11 A11B15]
///     A14] [A14B2 A14B6 A14B10 A14B14] |   A15] [A15B3 A15B7 A15B11 A15B15]
///                                      |
///
/// ----------------------------------------------------------------------------
///
///                           sum of 4 outer products
///
///        Acol0 ⊗ Brow0 + Acol1 ⊗ Brow1 + Acol2 ⊗ Brow2 + Acol3 ⊗ Brow3
///
///  [ A0B0 +  A1B1 +  A2B2 +  A3B3 ... ...  A0B12 +  A1B13 +  A2B14 +  A3B15]
///  [ A4B0 +  A5B1 +  A6B2 +  A7B3 ... ...  A4B12 +  A5B13 +  A6B14 +  A7B15]
///  [ A8B0 +  A9B1 + A10B2 + A11B3 ... ...  A8B12 +  A9B13 + A10B14 + A11B15]
///  [A12B0 + A13B1 + A14B2 + A15B3 ... ... A12B12 + A13B13 + A14B14 + A15B15]
///
/// ----------------------------------------------------------------------------
/// ```
///
/// This operation enables the folding of 4 outer products chained via the
/// accumulator into a single outer product.
///
/// For example:
///
/// ```mlir
/// %a0_ext = arith.extsi %a0 : vector<[4]xi8> to vector<[4]xi32>
/// %b0_ext = arith.extsi %b0 : vector<[4]xi8> to vector<[4]xi32>
///
/// %a1_ext = arith.extsi %a1 : vector<[4]xi8> to vector<[4]xi32>
/// %b1_ext = arith.extsi %b1 : vector<[4]xi8> to vector<[4]xi32>
///
/// %a2_ext = arith.extsi %a2 : vector<[4]xi8> to vector<[4]xi32>
/// %b2_ext = arith.extsi %b2 : vector<[4]xi8> to vector<[4]xi32>
///
/// %a3_ext = arith.extsi %a3 : vector<[4]xi8> to vector<[4]xi32>
/// %b3_ext = arith.extsi %b3 : vector<[4]xi8> to vector<[4]xi32>
///
/// %0 = arm_sme.outerproduct %a0_ext, %b0_ext : vector<[4]xi32>, vector<[4]xi32>
/// %1 = arm_sme.outerproduct %a1_ext, %b1_ext acc(%0) : vector<[4]xi32>, vector<[4]xi32>
/// %2 = arm_sme.outerproduct %a2_ext, %b2_ext acc(%1) : vector<[4]xi32>, vector<[4]xi32>
/// %3 = arm_sme.outerproduct %a3_ext, %b3_ext acc(%2) : vector<[4]xi32>, vector<[4]xi32>
/// ```
///
/// The 4 outer products in the example above can be fused into a single outer
/// product as follows:
///
/// ```mlir
/// %lhs0 = vector.interleave %a0, %a2 : vector<[4]xi8> -> vector<[8]xi8>
/// %lhs1 = vector.interleave %a1, %a3 : vector<[4]xi8> -> vector<[8]xi8>
/// %lhs = vector.interleave %lhs0, %lhs1 : vector<[8]xi8> -> vector<[16]xi8>
///
/// %rhs0 = vector.interleave %b0, %b2 : vector<[4]xi8> -> vector<[8]xi8>
/// %rhs1 = vector.interleave %b1, %b3 : vector<[4]xi8> -> vector<[8]xi8>
/// %rhs = vector.interleave %rhs0, %rhs1 : vector<[8]xi8> -> vector<[16]xi8>
///
/// %0 = arm_sme.smopa_4way %lhs, %rhs : vector<[16]xi8>, vector<[16]xi8> into vector<[4]x[4]xi32>
/// ```
///
/// This is implemented in the `-arm-sme-outer-product-fusion` pass.
///
/// Example: I8 to I32
/// ```mlir
/// %result = arm_sme.smopa_4way $lhs, $rhs : vector<[16]xi8>, vector<[16]xi8> into vector<[4]x[4]xi32>
/// ```
///
/// Example: I16 to I64
/// ```mlir
/// %result = arm_sme.smopa_4way $lhs, $rhs : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
/// ```
///
/// | Spec | Features |
/// | ---- | -------- |
/// | [SMOPA (4-way)](https://developer.arm.com/documentation/ddi0602/2023-09/SME-Instructions/SMOPA--4-way---Signed-integer-sum-of-outer-products-and-accumulate-) | +sme (32-bit), +sme-i16i64 (64-bit)|
#[mlir::op(
    "arm_sme.smopa_4way",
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
pub struct SMopa4WayOp<'a> {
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

impl<'a> crate::VerifyOp<'a> for SMopa4WayOp<'a> {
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
        accept smopa_4way_accept_0 {
            input: r#"func.func @arm_sme_smopa_4way_i8i8_to_i32(%vecA: vector<[16]xi8>, %vecB: vector<[16]xi8>) -> vector<[4]x[4]xi32> {
  %result = arm_sme.smopa_4way %vecA, %vecB : vector<[16]xi8>, vector<[16]xi8> into vector<[4]x[4]xi32>
  return %result : vector<[4]x[4]xi32>
}
"#,
            custom: r#"module {
  func.func @arm_sme_smopa_4way_i8i8_to_i32(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>) -> vector<[4]x[4]xi32> {
    %0 = arm_sme.smopa_4way %arg0, %arg1 : vector<[16]xi8>, vector<[16]xi8> into vector<[4]x[4]xi32>
    return %0 : vector<[4]x[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]x[4]xi32>, sym_name = "arm_sme_smopa_4way_i8i8_to_i32"}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>):
    %0 = "arm_sme.smopa_4way"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>}> : (vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]x[4]xi32>
    "func.return"(%0) : (vector<[4]x[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept smopa_4way_accept_1 {
            input: r#"func.func @arm_sme_smopa_4way_i16i16_to_i64(%vecA: vector<[8]xi16>, %vecB: vector<[8]xi16>) -> vector<[2]x[2]xi64> {
  %result = arm_sme.smopa_4way %vecA, %vecB : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
  return %result : vector<[2]x[2]xi64>
}
"#,
            custom: r#"module {
  func.func @arm_sme_smopa_4way_i16i16_to_i64(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>) -> vector<[2]x[2]xi64> {
    %0 = arm_sme.smopa_4way %arg0, %arg1 : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
    return %0 : vector<[2]x[2]xi64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xi16>, vector<[8]xi16>) -> vector<[2]x[2]xi64>, sym_name = "arm_sme_smopa_4way_i16i16_to_i64"}> ({
  ^bb0(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>):
    %0 = "arm_sme.smopa_4way"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>}> : (vector<[8]xi16>, vector<[8]xi16>) -> vector<[2]x[2]xi64>
    "func.return"(%0) : (vector<[2]x[2]xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify smopa_4way_reject_verify_2 {
            input: r#"func.func @arm_sme_smopa_4way__bad_tile_type(%vecA: vector<[8]xi16>, %vecB: vector<[8]xi16>) -> vector<[4]x[4]xi32>
{
  %0 = arm_sme.smopa_4way %vecA, %vecB : vector<[8]xi16>, vector<[8]xi16> into vector<[4]x[4]xi32>
  return %0 : vector<[4]x[4]xi32>
}
"#,
            error: r#"'arm_sme.smopa_4way' op failed to verify that tile element size equals input element size * 4"#,
        }
        reject_verify smopa_4way_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]x[4]xi32>, sym_name = "arm_sme_smopa_4way_i8i8_to_i32"}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>):
    %0 = "arm_sme.smopa_4way"(%arg0, %arg1, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 1>}> : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]x[4]xi32>
    "func.return"(%0) : (vector<[4]x[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arm_sme.smopa_4way' op failed to verify that `result` and `acc` have the same type"#,
        }
        reject_verify smopa_4way_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]x[4]xi32>, sym_name = "arm_sme_smopa_4way_i8i8_to_i32"}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>):
    %0 = "arm_sme.smopa_4way"(%arg0, %arg1, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0>}> : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]x[4]xi32>
    "func.return"(%0) : (vector<[4]x[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arm_sme.smopa_4way' op failed to verify that lhsMask has i1 element type and same shape as lhs"#,
        }
        reject_verify smopa_4way_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]x[4]xi32>, sym_name = "arm_sme_smopa_4way_i8i8_to_i32"}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>):
    %0 = "arm_sme.smopa_4way"(%arg0, %arg1, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0, 1, 0>}> : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]x[4]xi32>
    "func.return"(%0) : (vector<[4]x[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arm_sme.smopa_4way' op failed to verify that rhsMask has i1 element type and same shape as rhs"#,
        }
    }
}
