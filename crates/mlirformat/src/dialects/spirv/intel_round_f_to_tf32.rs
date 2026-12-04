#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.INTEL.RoundFToTF32`: See extension SPV_INTEL_tensor_float32_conversion
///
/// Convert value numerically from a 32-bit floating point type to tensor float32,
/// with rounding to the nearest even.
///
/// Result Type must be a scalar or vector of 32-bit floating-point type.
/// The component width must be 32 bits. Bit pattern in the Result represents a tensor float32 value.
///
/// Float Value must be a scalar or vector of floating-point type.
/// It must have the same number of components as Result Type. The component width must be 32 bits.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.RoundFToTF32 %0 : f32 to f32
/// %3 = spirv.RoundFToTF32 %2 : vector<3xf32> to vector<3xf32>
/// ```
#[mlir::op(
    "spirv.INTEL.RoundFToTF32",
    format = "$operand attr-dict `:` type($operand) `to` type($result)",
    results(result),
    traits(SameOperandsAndResultShape),
    types(
        "operand" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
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
                Tp::Elem(&Tp::Float(FloatKind::F32)),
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
            Tp::Float(FloatKind::F32),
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
                Tp::Elem(&Tp::Float(FloatKind::F32)),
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
pub struct INTELRoundFToTF32Op<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intel_roundftotf32_accept_0 {
            input: r#"spirv.func @f32_to_tf32(%arg0 : f32) "None" {
  %0 = spirv.INTEL.RoundFToTF32 %arg0 : f32 to f32
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @f32_to_tf32(%arg0: f32) "None" {
    %0 = spirv.INTEL.RoundFToTF32 %arg0 : f32 to f32
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> (), sym_name = "f32_to_tf32"}> ({
  ^bb0(%arg0: f32):
    %0 = "spirv.INTEL.RoundFToTF32"(%arg0) : (f32) -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept intel_roundftotf32_accept_1 {
            input: r#"spirv.func @f32_to_tf32_vec(%arg0 : vector<2xf32>) "None" {
  %0 = spirv.INTEL.RoundFToTF32 %arg0 : vector<2xf32> to vector<2xf32>
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @f32_to_tf32_vec(%arg0: vector<2xf32>) "None" {
    %0 = spirv.INTEL.RoundFToTF32 %arg0 : vector<2xf32> to vector<2xf32>
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<2xf32>) -> (), sym_name = "f32_to_tf32_vec"}> ({
  ^bb0(%arg0: vector<2xf32>):
    %0 = "spirv.INTEL.RoundFToTF32"(%arg0) : (vector<2xf32>) -> vector<2xf32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept intel_roundftotf32_accept_2 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, TensorFloat32RoundingINTEL], [SPV_INTEL_tensor_float32_conversion]> {
  spirv.func @f32_to_tf32(%arg0 : f32) "None" {
    %1 = spirv.INTEL.RoundFToTF32 %arg0 : f32 to f32
    spirv.Return
  }

  spirv.func @f32_to_tf32_vec(%arg0 : vector<2xf32>) "None" {
    %1 = spirv.INTEL.RoundFToTF32 %arg0 : vector<2xf32> to vector<2xf32>
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, TensorFloat32RoundingINTEL], [SPV_INTEL_tensor_float32_conversion]> {
    spirv.func @f32_to_tf32(%arg0: f32) "None" {
      %0 = spirv.INTEL.RoundFToTF32 %arg0 : f32 to f32
      spirv.Return
    }
    spirv.func @f32_to_tf32_vec(%arg0: vector<2xf32>) "None" {
      %0 = spirv.INTEL.RoundFToTF32 %arg0 : vector<2xf32> to vector<2xf32>
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage, TensorFloat32RoundingINTEL], [SPV_INTEL_tensor_float32_conversion]>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> (), sym_name = "f32_to_tf32"}> ({
    ^bb0(%arg1: f32):
      %1 = "spirv.INTEL.RoundFToTF32"(%arg1) : (f32) -> f32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<2xf32>) -> (), sym_name = "f32_to_tf32_vec"}> ({
    ^bb0(%arg0: vector<2xf32>):
      %0 = "spirv.INTEL.RoundFToTF32"(%arg0) : (vector<2xf32>) -> vector<2xf32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify intel_roundftotf32_reject_verify_3 {
            input: r#"spirv.func @f32_to_tf32_unsupported(%arg0 : f64) "None" {
  %0 = spirv.INTEL.RoundFToTF32 %arg0 : f64 to f32
  spirv.Return
}
"#,
            error: r#"'spirv.INTEL.RoundFToTF32' op operand #0 must be Float32 or fixed-length vector of Float32 values of length 2/3/4/8/16 of ranks 1, but got 'f64'"#,
        }
        reject_verify intel_roundftotf32_reject_verify_4 {
            input: r#"spirv.func @f32_to_tf32_vec_unsupported(%arg0 : vector<2xf32>) "None" {
  %0 = spirv.INTEL.RoundFToTF32 %arg0 : vector<2xf32> to vector<4xf32>
  spirv.Return
}
"#,
            error: r#"'spirv.INTEL.RoundFToTF32' op requires the same shape for all operands and results"#,
        }
    }
}
