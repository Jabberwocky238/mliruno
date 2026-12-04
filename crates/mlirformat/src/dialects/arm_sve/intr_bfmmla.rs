#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from arm_sve.gen.rs ----

/// `arm_sve.intr.bfmmla`: BFloat16 matrix multiply-accumulate
///
/// BFMMLA: BFloat16 matrix multiply-accumulate into 2×2 matrices";
///
/// This operation multiplies the 2x4 BFloat16 matrix held in each 128-bit
/// segment of the first source vector by the 4x2 BFloat16 matrix in the
/// corresponding segment of the second source vector, then accumulates
/// this intermediate result with the 2x2 Float32 matrix in the corresponding
/// segment of the accumulator vector, yielding the final 2x2 Float32
/// segment of the result.
///
/// Source:
/// https://developer.arm.com/documentation/100987/0000
#[mlir::op(
    "arm_sve.intr.bfmmla",
    format = "$acc `,` $src1 `,` $src2 attr-dict `:` type($src1) `to` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [
            K::Vector,
            K::Vector,
            K::Vector
        ],
        results = [K::Vector]
    ),
    types(
        "acc" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Elem(&Tp::Float(FloatKind::F32)),
            Tp::NumElements(
                Cmp::Eq,
                4
            )
        ]),
        "src1" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Elem(&Tp::Float(FloatKind::BF16)),
            Tp::NumElements(
                Cmp::Eq,
                8
            )
        ]),
        "src2" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Elem(&Tp::Float(FloatKind::BF16)),
            Tp::NumElements(
                Cmp::Eq,
                8
            )
        ]),
        "res" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Elem(&Tp::Float(FloatKind::F32)),
            Tp::NumElements(
                Cmp::Eq,
                4
            )
        ])
    ),
    matches(
        "all of {src1, src2} have same type" = Same(
            What::Type,
            &[
                "src1",
                "src2"
            ]
        ),
        "all of {acc, res} have same type" = Same(
            What::Type,
            &[
                "acc",
                "res"
            ]
        )
    )
)]
pub struct BfmmlaOp<'a> {
    #[slot(res)]
    pub acc: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src1_ty)]
    pub src2: ValueId,
    pub src1_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_bfmmla_accept_0 {
            input: r#"func.func @arm_sve_bfmmla(%a: vector<[8]xbf16>,
                          %b: vector<[8]xbf16>,
                          %c: vector<[4]xf32>) -> vector<[4]xf32> {
  %0 = arm_sve.intr.bfmmla %c, %a, %b : vector<[8]xbf16> to vector<[4]xf32>
  return %0 : vector<[4]xf32>
}
"#,
            custom: r#"module {
  func.func @arm_sve_bfmmla(%arg0: vector<[8]xbf16>, %arg1: vector<[8]xbf16>, %arg2: vector<[4]xf32>) -> vector<[4]xf32> {
    %0 = arm_sve.intr.bfmmla %arg2, %arg0, %arg1 : vector<[8]xbf16> to vector<[4]xf32>
    return %0 : vector<[4]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xbf16>, vector<[8]xbf16>, vector<[4]xf32>) -> vector<[4]xf32>, sym_name = "arm_sve_bfmmla"}> ({
  ^bb0(%arg0: vector<[8]xbf16>, %arg1: vector<[8]xbf16>, %arg2: vector<[4]xf32>):
    %0 = "arm_sve.intr.bfmmla"(%arg2, %arg0, %arg1) : (vector<[4]xf32>, vector<[8]xbf16>, vector<[8]xbf16>) -> vector<[4]xf32>
    "func.return"(%0) : (vector<[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify intr_bfmmla_reject_verify_1 {
            input: r#"func.func @bfmmla_fixed_dimension_acc(%acc: vector<4xf32>,
                                      %lhs: vector<[8]xbf16>,
                                      %rhs: vector<[8]xbf16>) -> vector<4xf32> {
  %0 = arm_sve.intr.bfmmla %acc, %lhs, %rhs : vector<[8]xbf16> to vector<4xf32>
  return %0 : vector<4xf32>
}
"#,
            error: r#"'arm_sve.intr.bfmmla' op operand #0 must be scalable vector of 32-bit float values of length 4, but got 'vector<4xf32>'"#,
        }
        reject_verify intr_bfmmla_reject_verify_2 {
            input: r#"func.func @bfmmla_fixed_dimension_lhs_rhs(%acc: vector<[4]xf32>,
                                          %lhs: vector<8xbf16>,
                                          %rhs: vector<8xbf16>) -> vector<[4]xf32> {
  %0 = arm_sve.intr.bfmmla %acc, %lhs, %rhs : vector<8xbf16> to vector<[4]xf32>
  return %0 : vector<[4]xf32>
}
"#,
            error: r#"'arm_sve.intr.bfmmla' op operand #1 must be scalable vector of bfloat16 type values of length 8, but got 'vector<8xbf16>'"#,
        }
    }
}
