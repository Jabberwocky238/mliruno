#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.MatMul`: Matrix Multiplication operator.
///
/// Performs two dimensional matrix multiplications.
///
/// A, B are the inputs with respective zero point values in A_zp, B_zp.
///
/// The behaviour is undefined if the accumulated result overflows or underflows.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_matmul
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_matmul
///
/// #### Example:
/// ```mlir
/// %2 = spirv.Tosa.MatMul %A, %B, %A_zp, %B_zp : !spirv.arm.tensor<8x2x3xi8>, !spirv.arm.tensor<8x3x8xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<8x2x8xi32>
/// %2 = spirv.Tosa.MatMul %A, %B, %A_zp, %B_zp : !spirv.arm.tensor<15x39x50xf16>, !spirv.arm.tensor<15x50x24xf16>, !spirv.arm.tensor<1xf16>, !spirv.arm.tensor<1xf16> -> !spirv.arm.tensor<15x39x24xf16>
/// ```
#[mlir::op(
    "spirv.Tosa.MatMul",
    format = "$A `,` $B `,` $A_zp `,` $B_zp attr-dict `:` qualified(type($A)) `,` qualified(type($B)) `,` qualified(type($A_zp)) `,` qualified(type($B_zp)) `->` qualified(type($output))",
    results(output),
    effects(),
    types(
        "A" = Tp::And(&[
            Tp::Dialect("spirv.arm.tensor"),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                3
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(8),
                    None
                ),
                Tp::Int(
                    Some(16),
                    None
                ),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::BF16),
                Tp::Float(FloatKind::F8E4M3FN),
                Tp::Float(FloatKind::F8E5M2)
            ]))
        ]),
        "B" = Tp::And(&[
            Tp::Dialect("spirv.arm.tensor"),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                3
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(8),
                    None
                ),
                Tp::Int(
                    Some(16),
                    None
                ),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::BF16),
                Tp::Float(FloatKind::F8E4M3FN),
                Tp::Float(FloatKind::F8E5M2)
            ]))
        ]),
        "A_zp" = Tp::And(&[
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            )
        ]),
        "B_zp" = Tp::And(&[
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            )
        ]),
        "output" = Tp::And(&[
            Tp::Dialect("spirv.arm.tensor"),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                3
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(32),
                    None
                ),
                Tp::Int(
                    Some(64),
                    None
                ),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32)
            ]))
        ])
    ),
    matches("all of {A, A_zp, B, B_zp} have same element type" = Same(
        What::Elem,
        &[
            "A",
            "A_zp",
            "B",
            "B_zp"
        ]
    ))
)]
pub struct TosaMatMulOp<'a> {
    #[slot(a_ty, name = "A")]
    pub a: ValueId,
    #[slot(b_ty, name = "B")]
    pub b: ValueId,
    #[slot(a_zp_ty, name = "A_zp")]
    pub a_zp: ValueId,
    #[slot(b_zp_ty, name = "B_zp")]
    pub b_zp: ValueId,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    pub a_zp_ty: Type<'a>,
    pub b_zp_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_matmul_doc {
            input: r#"spirv.ARM.Graph @g(%A: !spirv.arm.tensor<8x2x3xi8>, %B: !spirv.arm.tensor<8x3x8xi8>, %A_zp: !spirv.arm.tensor<1xi8>, %B_zp: !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<8x2x8xi32> {
  %2 = spirv.Tosa.MatMul %A, %B, %A_zp, %B_zp : !spirv.arm.tensor<8x2x3xi8>, !spirv.arm.tensor<8x3x8xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<8x2x8xi32>
  spirv.ARM.GraphOutputs %2 : !spirv.arm.tensor<8x2x8xi32>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<8x2x3xi8>, %arg1: !spirv.arm.tensor<8x3x8xi8>, %arg2: !spirv.arm.tensor<1xi8>, %arg3: !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<8x2x8xi32> {
    %0 = spirv.Tosa.MatMul %arg0, %arg1, %arg2, %arg3 : !spirv.arm.tensor<8x2x3xi8>, !spirv.arm.tensor<8x3x8xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<8x2x8xi32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<8x2x8xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<8x2x3xi8>, !spirv.arm.tensor<8x3x8xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<8x2x8xi32>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<8x2x3xi8>, %arg1: !spirv.arm.tensor<8x3x8xi8>, %arg2: !spirv.arm.tensor<1xi8>, %arg3: !spirv.arm.tensor<1xi8>):
    %0 = "spirv.Tosa.MatMul"(%arg0, %arg1, %arg2, %arg3) : (!spirv.arm.tensor<8x2x3xi8>, !spirv.arm.tensor<8x3x8xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<8x2x8xi32>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<8x2x8xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
