#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.FindSMsb`: Signed-integer most-significant bit, with Value interpreted as a signed integer
///
/// For positive numbers, the result will be the bit number of the most significant
/// 1-bit. For negative numbers, the result will be the bit number of the most
/// significant 0-bit. For a Value of 0 or -1, the result is -1.
///
/// Result Type and the type of Value must both be integer scalar or
/// integer vector types. Result Type and operand types must have the
/// same number of components with the same component width. Results are
/// computed per component.
///
/// This instruction is currently limited to 32-bit width components.
#[mlir::op(
    "spirv.GL.FindSMsb",
    format = "$operand `:` type($operand) attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    types(
        "operand" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::FixedVector,
                Tp::Elem(&Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                )),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ])
        ]),
        "result" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::FixedVector,
                Tp::Elem(&Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                )),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ])
        ])
    )
)]
pub struct GLFindSMsbOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gl_findsmsb_accept_0 {
            input: r#"func.func @findsmsb_scalar(%arg0 : i32) -> () {
  %2 = spirv.GL.FindSMsb %arg0 : i32
  return
}

func.func @findsmsb_vector(%arg0 : vector<3xi32>) -> () {
  %2 = spirv.GL.FindSMsb %arg0 : vector<3xi32>
  return
}
"#,
            custom: r#"module {
  func.func @findsmsb_scalar(%arg0: i32) {
    %0 = spirv.GL.FindSMsb %arg0 : i32
    return
  }
  func.func @findsmsb_vector(%arg0: vector<3xi32>) {
    %0 = spirv.GL.FindSMsb %arg0 : vector<3xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "findsmsb_scalar"}> ({
  ^bb0(%arg1: i32):
    %1 = "spirv.GL.FindSMsb"(%arg1) : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi32>) -> (), sym_name = "findsmsb_vector"}> ({
  ^bb0(%arg0: vector<3xi32>):
    %0 = "spirv.GL.FindSMsb"(%arg0) : (vector<3xi32>) -> vector<3xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify gl_findsmsb_reject_verify_1 {
            input: r#"func.func @findsmsb_error_scalar_i64(%arg0 : i64) -> () {
  %2 = spirv.GL.FindSMsb %arg0 : i64
  return
}
"#,
            error: r#"'spirv.GL.FindSMsb' op operand #0 must be Int32 or fixed-length vector of Int32 values of length 2/3/4/8/16 of ranks 1, but got 'i64'"#,
        }
    }
}
