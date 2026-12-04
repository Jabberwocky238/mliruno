#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sve.ummla`: Matrix-matrix multiply and accumulate op
///
/// UMMLA: Unsigned integer matrix multiply-accumulate.
///
/// This function maps to the UMMLA instruction, and it takes signless integer
/// operands that the operation interprets as unsigned. It partitions the inputs
/// into 128-bit quadwords, with the first input containing a row-by-row 2×2
/// matrix of 32-bit integers, the second input containing a row-by-row 2×8
/// matrix of 8-bit integers, and the third input containing a column-by-column
/// 8×2 matrix of 8-bit integers. For each quadword, they multiply the second
/// input matrix by the third input matrix using natural arithmetic and then add
/// the result to the first input using modular arithmetic.
///
/// Source:
/// https://developer.arm.com/documentation/100987/0000
#[mlir::op(
    "arm_sve.ummla",
    format = "$acc `,` $src1 `,` $src2 attr-dict `:` type($src1) `to` type($dst)",
    results(dst),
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
            Tp::Elem(&Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )),
            Tp::NumElements(
                Cmp::Eq,
                4
            )
        ]),
        "src1" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Elem(&Tp::Int(
                Some(8),
                Some(Sign::Signless)
            )),
            Tp::NumElements(
                Cmp::Eq,
                16
            )
        ]),
        "src2" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Elem(&Tp::Int(
                Some(8),
                Some(Sign::Signless)
            )),
            Tp::NumElements(
                Cmp::Eq,
                16
            )
        ]),
        "dst" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Elem(&Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )),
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
        "all of {acc, dst} have same type" = Same(
            What::Type,
            &[
                "acc",
                "dst"
            ]
        )
    )
)]
pub struct UmmlaOp<'a> {
    #[slot(dst)]
    pub acc: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src1_ty)]
    pub src2: ValueId,
    pub src1_ty: Type<'a>,
    pub dst: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ummla_accept_0 {
            input: r#"func.func @arm_sve_ummla(%a: vector<[16]xi8>,
                    %b: vector<[16]xi8>,
                    %c: vector<[4]xi32>) -> vector<[4]xi32> {
  %0 = arm_sve.ummla %c, %a, %b :
             vector<[16]xi8> to vector<[4]xi32>
  return %0 : vector<[4]xi32>
}
"#,
            custom: r#"module {
  func.func @arm_sve_ummla(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = arm_sve.ummla %arg2, %arg0, %arg1 : vector<[16]xi8> to vector<[4]xi32>
    return %0 : vector<[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>) -> vector<[4]xi32>, sym_name = "arm_sve_ummla"}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>):
    %0 = "arm_sve.ummla"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "func.return"(%0) : (vector<[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ummla_accept_1 {
            input: r#"func.func @arm_sve_ummla(%a: vector<[16]xi8>,
                    %b: vector<[16]xi8>,
                    %c: vector<[4]xi32>)
    -> vector<[4]xi32> {
  %0 = arm_sve.ummla %c, %a, %b :
               vector<[16]xi8> to vector<[4]xi32>
  return %0 : vector<[4]xi32>
}
"#,
            custom: r#"module {
  func.func @arm_sve_ummla(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = arm_sve.ummla %arg2, %arg0, %arg1 : vector<[16]xi8> to vector<[4]xi32>
    return %0 : vector<[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>) -> vector<[4]xi32>, sym_name = "arm_sve_ummla"}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>):
    %0 = "arm_sve.ummla"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "func.return"(%0) : (vector<[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
