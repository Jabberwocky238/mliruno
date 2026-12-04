#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sve.usmmla`: Matrix-matrix multiply and accumulate op
///
/// USMMLA: Unsigned by signed integer matrix multiply-accumulate.
///
/// The unsigned by signed integer matrix multiply-accumulate operation
/// multiplies the 2×8 matrix of unsigned 8-bit integer values held
/// the first source vector by the 8×2 matrix of signed 8-bit integer
/// values in the second source vector. The resulting 2×2 widened 32-bit
/// integer matrix product is then added to the 32-bit integer matrix
/// accumulator.
///
/// Source:
/// https://developer.arm.com/documentation/100987/0000
#[mlir::op(
    "arm_sve.usmmla",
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
pub struct UsmmlaOp<'a> {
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
        accept usmmla_accept_0 {
            input: r#"func.func @arm_sve_usmmla(%a: vector<[16]xi8>,
                    %b: vector<[16]xi8>,
                    %c: vector<[4]xi32>) -> vector<[4]xi32> {
  %0 = arm_sve.usmmla %c, %a, %b :
             vector<[16]xi8> to vector<[4]xi32>
  return %0 : vector<[4]xi32>
}
"#,
            custom: r#"module {
  func.func @arm_sve_usmmla(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = arm_sve.usmmla %arg2, %arg0, %arg1 : vector<[16]xi8> to vector<[4]xi32>
    return %0 : vector<[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>) -> vector<[4]xi32>, sym_name = "arm_sve_usmmla"}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>):
    %0 = "arm_sve.usmmla"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "func.return"(%0) : (vector<[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept usmmla_accept_1 {
            input: r#"func.func @arm_sve_usmmla(%a: vector<[16]xi8>,
                    %b: vector<[16]xi8>,
                    %c: vector<[4]xi32>)
    -> vector<[4]xi32> {
  %0 = arm_sve.usmmla %c, %a, %b :
               vector<[16]xi8> to vector<[4]xi32>
  return %0 : vector<[4]xi32>
}
"#,
            custom: r#"module {
  func.func @arm_sve_usmmla(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = arm_sve.usmmla %arg2, %arg0, %arg1 : vector<[16]xi8> to vector<[4]xi32>
    return %0 : vector<[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>) -> vector<[4]xi32>, sym_name = "arm_sve_usmmla"}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>):
    %0 = "arm_sve.usmmla"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "func.return"(%0) : (vector<[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
