#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.INTEL.ConvertFToBF16`: See extension SPV_INTEL_bfloat16_conversion
///
/// Convert value numerically from 32-bit floating point to bfloat16,
/// which is represented as a 16-bit unsigned integer.
///
/// Result Type must be a scalar or vector of integer type.
/// The component width must be 16 bits. Bit pattern in the Result represents a bfloat16 value.
///
/// Float Value must be a scalar or vector of floating-point type.
/// It must have the same number of components as Result Type. The component width must be 32 bits.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.ConvertFToBF16 %0 : f32 to i16
/// %3 = spirv.ConvertFToBF16 %2 : vector<3xf32> to vector<3xi16>
/// ```
#[mlir::op(
    "spirv.INTEL.ConvertFToBF16",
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
        ])
    )
)]
pub struct INTELConvertFToBF16Op<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intel_convertftobf16_accept_0 {
            input: r#"spirv.func @f32_to_bf16(%arg0 : f32) "None" {
  %0 = spirv.INTEL.ConvertFToBF16 %arg0 : f32 to i16
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @f32_to_bf16(%arg0: f32) "None" {
    %0 = spirv.INTEL.ConvertFToBF16 %arg0 : f32 to i16
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32) -> (), sym_name = "f32_to_bf16"}> ({
  ^bb0(%arg0: f32):
    %0 = "spirv.INTEL.ConvertFToBF16"(%arg0) : (f32) -> i16
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept intel_convertftobf16_accept_1 {
            input: r#"spirv.func @f32_to_bf16_vec(%arg0 : vector<2xf32>) "None" {
  %0 = spirv.INTEL.ConvertFToBF16 %arg0 : vector<2xf32> to vector<2xi16>
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @f32_to_bf16_vec(%arg0: vector<2xf32>) "None" {
    %0 = spirv.INTEL.ConvertFToBF16 %arg0 : vector<2xf32> to vector<2xi16>
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<2xf32>) -> (), sym_name = "f32_to_bf16_vec"}> ({
  ^bb0(%arg0: vector<2xf32>):
    %0 = "spirv.INTEL.ConvertFToBF16"(%arg0) : (vector<2xf32>) -> vector<2xi16>
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept intel_convertftobf16_accept_2 {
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
        reject_verify intel_convertftobf16_reject_verify_3 {
            input: r#"spirv.func @f32_to_bf16_unsupported(%arg0 : f64) "None" {
  %0 = spirv.INTEL.ConvertFToBF16 %arg0 : f64 to i16
  spirv.Return
}
"#,
            error: r#"'spirv.INTEL.ConvertFToBF16' op operand #0 must be Float32 or fixed-length vector of Float32 values of length 2/3/4/8/16 of ranks 1, but got 'f64'"#,
        }
        reject_verify intel_convertftobf16_reject_verify_4 {
            input: r#"spirv.func @f32_to_bf16_vec_unsupported(%arg0 : vector<2xf32>) "None" {
  %0 = spirv.INTEL.ConvertFToBF16 %arg0 : vector<2xf32> to vector<4xi16>
  spirv.Return
}
"#,
            error: r#"'spirv.INTEL.ConvertFToBF16' op requires the same shape for all operands and results"#,
        }
    }
}
