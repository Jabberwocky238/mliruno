#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from arm_neon.gen.rs ----

/// `arm_neon.intr.bfmmla`: BFloat16 matrix multiply-accumulate to single-precision
///
/// BFMMLA: BFloat16 matrix multiply-accumulate to single-precision.
///
/// The operation multiplies the 2x4 BFloat16 matrix in the first source vector
/// with the 4x2 BFloat16 matrix in the second source vector, then accumulates
/// this intermediate result with the 2x2 Float32 matrix in the accumulator
/// vector, yielding the final 2x2 Float32 result.
///
/// Source:
/// https://developer.arm.com/architectures/instruction-sets/intrinsics/vbfmmlaq_f32
#[mlir::op(
    "arm_neon.intr.bfmmla",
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
            Tp::Shape(&[4]),
            Tp::FixedVector,
            Tp::Elem(&Tp::Float(FloatKind::F32))
        ]),
        "src1" = Tp::And(&[
            Tp::Shape(&[8]),
            Tp::FixedVector,
            Tp::Elem(&Tp::Float(FloatKind::BF16))
        ]),
        "src2" = Tp::And(&[
            Tp::Shape(&[8]),
            Tp::FixedVector,
            Tp::Elem(&Tp::Float(FloatKind::BF16))
        ]),
        "res" = Tp::And(&[
            Tp::Shape(&[4]),
            Tp::FixedVector,
            Tp::Elem(&Tp::Float(FloatKind::F32))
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
            input: r#"func.func @arm_neon_bfmmla(%a: vector<8xbf16>,
                           %b: vector<8xbf16>,
                           %c: vector<4xf32>) -> vector<4xf32> {
  %0 = arm_neon.intr.bfmmla %c, %a, %b : vector<8xbf16> to vector<4xf32>
  return %0 : vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @arm_neon_bfmmla(%arg0: vector<8xbf16>, %arg1: vector<8xbf16>, %arg2: vector<4xf32>) -> vector<4xf32> {
    %0 = arm_neon.intr.bfmmla %arg2, %arg0, %arg1 : vector<8xbf16> to vector<4xf32>
    return %0 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xbf16>, vector<8xbf16>, vector<4xf32>) -> vector<4xf32>, sym_name = "arm_neon_bfmmla"}> ({
  ^bb0(%arg0: vector<8xbf16>, %arg1: vector<8xbf16>, %arg2: vector<4xf32>):
    %0 = "arm_neon.intr.bfmmla"(%arg2, %arg0, %arg1) : (vector<4xf32>, vector<8xbf16>, vector<8xbf16>) -> vector<4xf32>
    "func.return"(%0) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept intr_bfmmla_accept_1 {
            input: r#"llvm.func @arm_neon_bfmmla(%arg0: vector<8xbf16>,
                           %arg1: vector<8xbf16>,
                           %arg2: vector<4xf32>) -> vector<4xf32> {
  %0 = "arm_neon.intr.bfmmla"(%arg2, %arg0, %arg1) :
    (vector<4xf32>, vector<8xbf16>, vector<8xbf16>)
        -> vector<4xf32>
  llvm.return %0 : vector<4xf32>
}
"#,
            custom: r#"module {
  llvm.func @arm_neon_bfmmla(%arg0: vector<8xbf16>, %arg1: vector<8xbf16>, %arg2: vector<4xf32>) -> vector<4xf32> {
    %0 = arm_neon.intr.bfmmla %arg2, %arg0, %arg1 : vector<8xbf16> to vector<4xf32>
    llvm.return %0 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<4xf32> (vector<8xbf16>, vector<8xbf16>, vector<4xf32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_neon_bfmmla", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<8xbf16>, %arg1: vector<8xbf16>, %arg2: vector<4xf32>):
    %0 = "arm_neon.intr.bfmmla"(%arg2, %arg0, %arg1) : (vector<4xf32>, vector<8xbf16>, vector<8xbf16>) -> vector<4xf32>
    "llvm.return"(%0) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify intr_bfmmla_reject_verify_2 {
            input: r#"func.func @bfmmla_invalid_dimension_acc(%acc: vector<8xf32>,
                                        %lhs: vector<8xbf16>,
                                        %rhs: vector<8xbf16>) -> vector<8xf32> {
  %0 = arm_neon.intr.bfmmla %acc, %lhs, %rhs : vector<8xbf16> to vector<8xf32>
  return %0 : vector<8xf32>
}
"#,
            error: r#"'arm_neon.intr.bfmmla' op operand #0 must be a vector with length 4 of 32-bit float values, but got 'vector<8xf32>'"#,
        }
        reject_verify intr_bfmmla_reject_verify_3 {
            input: r#"func.func @bfmmla_invalid_element_type_acc(%acc: vector<4xi32>,
                                           %lhs: vector<8xbf16>,
                                           %rhs: vector<8xbf16>) -> vector<4xi32> {
  %0 = arm_neon.intr.bfmmla %acc, %lhs, %rhs : vector<8xbf16> to vector<4xi32>
  return %0 : vector<4xi32>
}
"#,
            error: r#"'arm_neon.intr.bfmmla' op operand #0 must be a vector with length 4 of 32-bit float values, but got 'vector<4xi32>'"#,
        }
    }
}
