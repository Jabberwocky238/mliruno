#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.CL.exp10`: Compute the base-10 exponential of x.
///
/// Result Type and x must be floating-point or vector(2,3,4,8,16) of
/// floating-point values.
///
/// All of the operands, including the Result Type operand,
/// must be of the same type.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.CL.exp10 %0 : f32
/// %3 = spirv.CL.exp10 %1 : vector<3xf16>
/// ```
#[mlir::op(
    "spirv.CL.exp10",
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
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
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
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64)
                ])),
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
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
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
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64)
                ])),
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
pub struct CLExp10Op<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cl_exp10_accept_0 {
            input: r#"func.func @exp10(%arg0 : f32) -> () {
  %2 = spirv.CL.exp10 %arg0 : f32
  return
}

func.func @exp10vec(%arg0 : vector<3xf16>) -> () {
  %2 = spirv.CL.exp10 %arg0 : vector<3xf16>
  return
}
"#,
            custom: r#"module {
  func.func @exp10(%arg0: f32) {
    %0 = spirv.CL.exp10 %arg0 : f32
    return
  }
  func.func @exp10vec(%arg0: vector<3xf16>) {
    %0 = spirv.CL.exp10 %arg0 : vector<3xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "exp10"}> ({
  ^bb0(%arg1: f32):
    %1 = "spirv.CL.exp10"(%arg1) : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xf16>) -> (), sym_name = "exp10vec"}> ({
  ^bb0(%arg0: vector<3xf16>):
    %0 = "spirv.CL.exp10"(%arg0) : (vector<3xf16>) -> vector<3xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify cl_exp10_reject_verify_1 {
            input: r#"func.func @exp10(%arg0 : i32) -> () {
  %2 = spirv.CL.exp10 %arg0 : i32
  return
}
"#,
            error: r#"'spirv.CL.exp10' op operand #0 must be 16/32/64-bit float or fixed-length vector of 16/32/64-bit float values of length 2/3/4/8/16 of ranks 1, but got 'i32'"#,
        }
        reject_verify cl_exp10_reject_verify_2 {
            input: r#"func.func @exp10(%arg0 : vector<5xf32>) -> () {
  %2 = spirv.CL.exp10 %arg0 : vector<5xf32>
  return
}
"#,
            error: r#"'spirv.CL.exp10' op operand #0 must be 16/32/64-bit float or fixed-length vector of 16/32/64-bit float values of length 2/3/4/8/16 of ranks 1, but got 'vector<5xf32>'"#,
        }
    }
}
