#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.FAdd`: Floating-point addition of Operand 1 and Operand 2.
///
/// Result Type must be a scalar or vector of floating-point type.
///
/// The types of Operand 1 and Operand 2 both must be the same as Result
/// Type.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %4 = spirv.FAdd %0, %1 : f32
/// %5 = spirv.FAdd %2, %3 : vector<4xf32>
/// ```
#[mlir::op(
    "spirv.FAdd",
    format = "$operand1 `,` $operand2 attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsCommutative
    ),
    effects(),
    types(
        "operand1" = Tp::Or(&[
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
            ]),
            Tp::Dialect("spirv.coopmatrix")
        ]),
        "operand2" = Tp::Or(&[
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
            ]),
            Tp::Dialect("spirv.coopmatrix")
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
            ]),
            Tp::Dialect("spirv.coopmatrix")
        ])
    ),
    matches("all of {operand1, operand2, result} have same type" = Same(
        What::Type,
        &[
            "operand1",
            "operand2",
            "result"
        ]
    ))
)]
pub struct FAddOp<'a> {
    #[slot(result)]
    pub operand1: ValueId,
    #[slot(result)]
    pub operand2: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept fadd_accept_0 {
            input: r#"func.func @fadd_scalar(%arg: f32) -> f32 {
  %0 = spirv.FAdd %arg, %arg : f32
  return %0 : f32
}
"#,
            custom: r#"module {
  func.func @fadd_scalar(%arg0: f32) -> f32 {
    %0 = spirv.FAdd %arg0, %arg0 : f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> f32, sym_name = "fadd_scalar"}> ({
  ^bb0(%arg0: f32):
    %0 = "spirv.FAdd"(%arg0, %arg0) : (f32, f32) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fadd_accept_1 {
            input: r#"spirv.module Logical OpenCL requires #spirv.vce<v1.0, [Kernel, Linkage], []> {
spirv.func @fadd_decorations(%arg: f32) -> f32 "None" {
  %0 = spirv.FAdd %arg, %arg {fp_fast_math_mode = #spirv.fastmath_mode<NotNaN|NotInf|NSZ>} : f32
  spirv.ReturnValue %0 : f32
}
}
"#,
            custom: r#"module {
  spirv.module Logical OpenCL requires #spirv.vce<v1.0, [Kernel, Linkage], []> {
    spirv.func @fadd_decorations(%arg0: f32) -> f32 "None" {
      %0 = spirv.FAdd %arg0, %arg0 {fp_fast_math_mode = #spirv.fastmath_mode<NotNaN|NotInf|NSZ>} : f32
      spirv.ReturnValue %0 : f32
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<OpenCL>, vce_triple = #spirv.vce<v1.0, [Kernel, Linkage], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> f32, sym_name = "fadd_decorations"}> ({
    ^bb0(%arg0: f32):
      %0 = "spirv.FAdd"(%arg0, %arg0) {fp_fast_math_mode = #spirv.fastmath_mode<NotNaN|NotInf|NSZ>} : (f32, f32) -> f32
      "spirv.ReturnValue"(%0) : (f32) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fadd_accept_2 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.func @foo(%a: f32, %b: f32, %c: f32) -> f32 "None" {
    %add = spirv.FAdd %a, %b: f32
    %mul = spirv.FMul %add, %c: f32
    spirv.ReturnValue %mul: f32
  }
}

spirv.module Logical GLSL450 {
  spirv.func @foo(%a: f32, %b: f32, %c: f32) -> f32 "None" {
    %add = spirv.FAdd %a, %c: f32
    %mul = spirv.FMul %add, %b: f32
    spirv.ReturnValue %mul: f32
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.func @foo(%arg0: f32, %arg1: f32, %arg2: f32) -> f32 "None" {
      %0 = spirv.FAdd %arg0, %arg1 : f32
      %1 = spirv.FMul %0, %arg2 : f32
      spirv.ReturnValue %1 : f32
    }
  }
  spirv.module Logical GLSL450 {
    spirv.func @foo(%arg0: f32, %arg1: f32, %arg2: f32) -> f32 "None" {
      %0 = spirv.FAdd %arg0, %arg2 : f32
      %1 = spirv.FMul %0, %arg1 : f32
      spirv.ReturnValue %1 : f32
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f32, f32) -> f32, sym_name = "foo"}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %2 = "spirv.FAdd"(%arg3, %arg4) : (f32, f32) -> f32
      %3 = "spirv.FMul"(%2, %arg5) : (f32, f32) -> f32
      "spirv.ReturnValue"(%3) : (f32) -> ()
    }) : () -> ()
  }) : () -> ()
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f32, f32) -> f32, sym_name = "foo"}> ({
    ^bb0(%arg0: f32, %arg1: f32, %arg2: f32):
      %0 = "spirv.FAdd"(%arg0, %arg2) : (f32, f32) -> f32
      %1 = "spirv.FMul"(%0, %arg1) : (f32, f32) -> f32
      "spirv.ReturnValue"(%1) : (f32) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify fadd_reject_verify_3 {
            input: r#"func.func @fadd_bf16_scalar(%arg: bf16) -> bf16 {
  %0 = spirv.FAdd %arg, %arg : bf16
  return %0 : bf16
}
"#,
            error: r#"'spirv.FAdd' op operand #0 must be 16/32/64-bit float or fixed-length vector of 16/32/64-bit float values of length 2/3/4/8/16 of ranks 1 or Cooperative Matrix of 16/32/64-bit float values, but got 'bf16'"#,
        }
        reject_verify fadd_reject_verify_4 {
            input: r#"spirv.func @fadd(%a: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>,
                 %b: !spirv.coopmatrix<2x2xf32, Subgroup, MatrixAcc>) "None" {
  %q = "spirv.FAdd"(%a, %b) :
    (!spirv.coopmatrix<2x2xf32, Subgroup, MatrixA>, !spirv.coopmatrix<2x2xf32, Subgroup, MatrixAcc>)
    -> !spirv.coopmatrix<2x2xf32, Subgroup, MatrixAcc>
  spirv.Return
}
"#,
            error: r#"'spirv.FAdd' op failed to verify that all of {operand1, operand2, result} have same type"#,
        }
    }
}
