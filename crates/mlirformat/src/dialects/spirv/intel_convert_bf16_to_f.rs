#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.INTEL.ConvertBF16ToF`: See extension SPV_INTEL_bfloat16_conversion
///
/// Interpret a 16-bit integer as bfloat16 and convert the value numerically to 32-bit floating point type.
///
/// Result Type must be a scalar or vector of floating-point. The component width must be 32 bits.
///
/// Bfloat16 Value must be a scalar or vector of integer type, which is interpreted as a bfloat16 type.
/// The type must have the same number of components as the Result Type. The component width must be 16 bits.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.ConvertBF16ToF %0 : i16 to f32
/// %3 = spirv.ConvertBF16ToF %2 : vector<3xi16> to vector<3xf32>
/// ```
#[mlir::op(
    "spirv.INTEL.ConvertBF16ToF",
    format = "$operand attr-dict `:` type($operand) `to` type($result)",
    results(result),
    traits(SameOperandsAndResultShape),
    types(
        "operand" = Tp::Or(&[
            Tp::Int(
                Some(16),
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
                    Some(16),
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
pub struct INTELConvertBF16ToFOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intel_convertbf16tof_accept_0 {
            input: r#"spirv.func @bf16_to_f32(%arg0 : i16) "None" {
  %0 = spirv.INTEL.ConvertBF16ToF %arg0 : i16 to f32
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @bf16_to_f32(%arg0: i16) "None" {
    %0 = spirv.INTEL.ConvertBF16ToF %arg0 : i16 to f32
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i16) -> (), sym_name = "bf16_to_f32"}> ({
  ^bb0(%arg0: i16):
    %0 = "spirv.INTEL.ConvertBF16ToF"(%arg0) : (i16) -> f32
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept intel_convertbf16tof_accept_1 {
            input: r#"spirv.func @bf16_to_f32_vec(%arg0 : vector<2xi16>) "None" {
    %0 = spirv.INTEL.ConvertBF16ToF %arg0 : vector<2xi16> to vector<2xf32>
    spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @bf16_to_f32_vec(%arg0: vector<2xi16>) "None" {
    %0 = spirv.INTEL.ConvertBF16ToF %arg0 : vector<2xi16> to vector<2xf32>
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<2xi16>) -> (), sym_name = "bf16_to_f32_vec"}> ({
  ^bb0(%arg0: vector<2xi16>):
    %0 = "spirv.INTEL.ConvertBF16ToF"(%arg0) : (vector<2xi16>) -> vector<2xf32>
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept intel_convertbf16tof_accept_2 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, Bfloat16ConversionINTEL, Int16], [SPV_INTEL_bfloat16_conversion]> {
  spirv.func @f32_to_bf16(%arg0 : f32) "None" {
    %0 = spirv.INTEL.ConvertFToBF16 %arg0 : f32 to i16
    spirv.Return
  }

  spirv.func @f32_to_bf16_vec(%arg0 : vector<2xf32>) "None" {
    %0 = spirv.INTEL.ConvertFToBF16 %arg0 : vector<2xf32> to vector<2xi16>
    spirv.Return
  }

  spirv.func @bf16_to_f32(%arg0 : i16) "None" {
    %0 = spirv.INTEL.ConvertBF16ToF %arg0 : i16 to f32
    spirv.Return
  }

  spirv.func @bf16_to_f32_vec(%arg0 : vector<2xi16>) "None" {
    %0 = spirv.INTEL.ConvertBF16ToF %arg0 : vector<2xi16> to vector<2xf32>
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, Bfloat16ConversionINTEL, Int16], [SPV_INTEL_bfloat16_conversion]> {
    spirv.func @f32_to_bf16(%arg0: f32) "None" {
      %0 = spirv.INTEL.ConvertFToBF16 %arg0 : f32 to i16
      spirv.Return
    }
    spirv.func @f32_to_bf16_vec(%arg0: vector<2xf32>) "None" {
      %0 = spirv.INTEL.ConvertFToBF16 %arg0 : vector<2xf32> to vector<2xi16>
      spirv.Return
    }
    spirv.func @bf16_to_f32(%arg0: i16) "None" {
      %0 = spirv.INTEL.ConvertBF16ToF %arg0 : i16 to f32
      spirv.Return
    }
    spirv.func @bf16_to_f32_vec(%arg0: vector<2xi16>) "None" {
      %0 = spirv.INTEL.ConvertBF16ToF %arg0 : vector<2xi16> to vector<2xf32>
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage, Bfloat16ConversionINTEL, Int16], [SPV_INTEL_bfloat16_conversion]>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> (), sym_name = "f32_to_bf16"}> ({
    ^bb0(%arg3: f32):
      %3 = "spirv.INTEL.ConvertFToBF16"(%arg3) : (f32) -> i16
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<2xf32>) -> (), sym_name = "f32_to_bf16_vec"}> ({
    ^bb0(%arg2: vector<2xf32>):
      %2 = "spirv.INTEL.ConvertFToBF16"(%arg2) : (vector<2xf32>) -> vector<2xi16>
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i16) -> (), sym_name = "bf16_to_f32"}> ({
    ^bb0(%arg1: i16):
      %1 = "spirv.INTEL.ConvertBF16ToF"(%arg1) : (i16) -> f32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<2xi16>) -> (), sym_name = "bf16_to_f32_vec"}> ({
    ^bb0(%arg0: vector<2xi16>):
      %0 = "spirv.INTEL.ConvertBF16ToF"(%arg0) : (vector<2xi16>) -> vector<2xf32>
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify intel_convertbf16tof_reject_verify_3 {
            input: r#"spirv.func @bf16_to_f32_unsupported(%arg0 : i16) "None" {
  %0 = spirv.INTEL.ConvertBF16ToF %arg0 : i16 to f16
  spirv.Return
}
"#,
            error: r#"'spirv.INTEL.ConvertBF16ToF' op result #0 must be Float32 or fixed-length vector of Float32 values of length 2/3/4/8/16 of ranks 1, but got 'f16'"#,
        }
        reject_verify intel_convertbf16tof_reject_verify_4 {
            input: r#"spirv.func @bf16_to_f32_vec_unsupported(%arg0 : vector<2xi16>) "None" {
  %0 = spirv.INTEL.ConvertBF16ToF %arg0 : vector<2xi16> to vector<3xf32>
  spirv.Return
}
"#,
            error: r#"'spirv.INTEL.ConvertBF16ToF' op requires the same shape for all operands and results"#,
        }
    }
}
