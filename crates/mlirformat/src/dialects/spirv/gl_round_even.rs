#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.RoundEven`: Rounds to the nearest even whole number
///
/// Result is the value equal to the nearest whole number to x. A fractional
/// part of 0.5 will round toward the nearest even whole number. (Both 3.5 and
/// 4.5 for x will be 4.0.)
///
/// The operand x must be a scalar or vector whose component type is
/// floating-point.
///
/// Result Type and the type of x must be the same type. Results are computed
/// per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.RoundEven %0 : f32
/// %3 = spirv.GL.RoundEven %1 : vector<3xf16>
/// ```
#[mlir::op(
    "spirv.GL.RoundEven",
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
pub struct GLRoundEvenOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gl_roundeven_accept_0 {
            input: r#"func.func @round(%arg0 : f32) -> () {
  %2 = spirv.GL.Round %arg0 : f32
  return
}

func.func @roundvec(%arg0 : vector<3xf16>) -> () {
  %2 = spirv.GL.Round %arg0 : vector<3xf16>
  return
}


func.func @round_even(%arg0 : f32) -> () {
  %2 = spirv.GL.RoundEven %arg0 : f32
  return
}

func.func @round_even_vec(%arg0 : vector<3xf16>) -> () {
  %2 = spirv.GL.RoundEven %arg0 : vector<3xf16>
  return
}
"#,
            custom: r#"module {
  func.func @round(%arg0: f32) {
    %0 = spirv.GL.Round %arg0 : f32
    return
  }
  func.func @roundvec(%arg0: vector<3xf16>) {
    %0 = spirv.GL.Round %arg0 : vector<3xf16>
    return
  }
  func.func @round_even(%arg0: f32) {
    %0 = spirv.GL.RoundEven %arg0 : f32
    return
  }
  func.func @round_even_vec(%arg0: vector<3xf16>) {
    %0 = spirv.GL.RoundEven %arg0 : vector<3xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "round"}> ({
  ^bb0(%arg3: f32):
    %3 = "spirv.GL.Round"(%arg3) : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xf16>) -> (), sym_name = "roundvec"}> ({
  ^bb0(%arg2: vector<3xf16>):
    %2 = "spirv.GL.Round"(%arg2) : (vector<3xf16>) -> vector<3xf16>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> (), sym_name = "round_even"}> ({
  ^bb0(%arg1: f32):
    %1 = "spirv.GL.RoundEven"(%arg1) : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xf16>) -> (), sym_name = "round_even_vec"}> ({
  ^bb0(%arg0: vector<3xf16>):
    %0 = "spirv.GL.RoundEven"(%arg0) : (vector<3xf16>) -> vector<3xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
