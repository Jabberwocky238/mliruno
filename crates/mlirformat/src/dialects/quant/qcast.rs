#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `quant.qcast`: Quantize cast operation
///
/// Convert a floating-point value to a quantized type. The quantization
/// process consists of the following steps:
///
/// ```text
/// def quantize(expressedValue: expressedType) -> quantizedType:
///     zeroPointFloat = convertIntToFloat(zeroPoint, expressedType)
///     scaledValue = expressedValue / scale
///     storedValueFloat = scaledValue + zeroPointFloat
///     storedValue = convertFloatToInt(storedValueFloat, storageType)
///     storedValueClamped = clamp(storedValue, storageMin, storageMax)
///     quantizedValue = reinterpretCast(storedValueClamped, quantizedType)
///     return quantizedValue
/// ```
///
/// Here, `storageType`, `storageMin`, `storageMax`, `expressedType`, `scale`,
/// and `zeroPoint` are obtained from the corresponding parameters encoded in
/// `quantizedType`. For per-channel quantization, the appropriate `scale` and
/// `zeroPoint` values are used for each tensor element computation according
/// to the channel the element belongs to.
///
/// The numerical results produced by the algorithm above may vary depending on
/// the rounding methods used by `convertIntToFloat()`, `convertFloatToInt()`,
/// `clamp()`, division (`/`), and addition (`+`). This operation does not
/// define specific rounding methods; instead, it is the responsibility of a
/// transform pipeline to determine which rounding method to apply when this
/// operation is broken down into lower-level dialects.
///
/// The operation must satisfy the following syntactic constraints:
///
/// - Operand `input` must be a floating-point scalar or tensor.
///
/// - The result type must be a scalar or tensor of type `!quant.uniform`.
///
/// - The `expressedType` parameter in the `!quant.uniform` type of the result
///   must match the floating-point type of the input.
///
/// - The operand and result types must be both scalars or both tensors. If
///   tensors, they must be both ranked or both unranked. If ranked, both must
///   have the same shape, including matching static and dynamic dimensions.
///
/// - If the result uses per-channel quantization, its `!quant.uniform` type
///   must adhere to the [Per-axis quantization
///   integrity](#per-axis-quantization-integrity) guidelines.
///
/// Examples:
///
/// ```text
/// // Quantize a scalar floating-point value
/// %result = quant.qcast %input : f32 to !quant.uniform<i8:f32, 2.0>
///
/// // Quantize a dynamically shaped tensor of quantized values
/// %result = quant.qcast %input : tensor<?xf32> to tensor<?x!quant.uniform<i8:f32, 2.0>>
///
/// // Quantize an unranked tensor using per-axis quantization information
/// %result = quant.qcast %input : tensor<*xf32> to tensor<*x!quant.uniform<i8:f32:1, {2.0, 3.0}>>
/// ```
#[mlir::op(
    "quant.qcast",
    format = "$input attr-dict `:` type($input) `to` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types("input" = Tp::Or(&[
        Tp::AnyFloat,
        Tp::And(&[
            Tp::Tensor,
            Tp::Elem(&Tp::AnyFloat)
        ])
    ]))
)]
pub struct QuantizeCastOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept qcast_accept_0 {
            input: r#"!qalias = !quant.uniform<i8:f32, 1.0>
func.func @qcast_scalar(%arg0: f32) {
  %0 = quant.qcast %arg0 : f32 to !qalias
  return
}
"#,
            custom: r#"module {
  func.func @qcast_scalar(%arg0: f32) {
    %0 = quant.qcast %arg0 : f32 to !quant.uniform<i8:f32, 1.000000e+00>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "qcast_scalar"}> ({
  ^bb0(%arg0: f32):
    %0 = "quant.qcast"(%arg0) : (f32) -> !quant.uniform<i8:f32, 1.000000e+00>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept qcast_accept_1 {
            input: r#"!qalias = !quant.uniform<i8:f32, 1.0>
func.func @qcast_unranked(%arg0: tensor<*xf32>) {
  %0 = quant.qcast %arg0 : tensor<*xf32> to tensor<*x!qalias>
  return
}
"#,
            custom: r#"module {
  func.func @qcast_unranked(%arg0: tensor<*xf32>) {
    %0 = quant.qcast %arg0 : tensor<*xf32> to tensor<*x!quant.uniform<i8:f32, 1.000000e+00>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<*xf32>) -> (), sym_name = "qcast_unranked"}> ({
  ^bb0(%arg0: tensor<*xf32>):
    %0 = "quant.qcast"(%arg0) : (tensor<*xf32>) -> tensor<*x!quant.uniform<i8:f32, 1.000000e+00>>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept qcast_accept_2 {
            input: r#"!qalias = !quant.uniform<i8:f32, 2.0:10>
func.func @qcast_per_layer_scalar(%arg0: f32) -> !qalias {
  %0 = quant.qcast %arg0 : f32 to !qalias
  return %0 : !qalias
}
"#,
            custom: r#"module {
  func.func @qcast_per_layer_scalar(%arg0: f32) -> !quant.uniform<i8:f32, 2.000000e+00:10> {
    %0 = quant.qcast %arg0 : f32 to !quant.uniform<i8:f32, 2.000000e+00:10>
    return %0 : !quant.uniform<i8:f32, 2.000000e+00:10>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> !quant.uniform<i8:f32, 2.000000e+00:10>, sym_name = "qcast_per_layer_scalar"}> ({
  ^bb0(%arg0: f32):
    %0 = "quant.qcast"(%arg0) : (f32) -> !quant.uniform<i8:f32, 2.000000e+00:10>
    "func.return"(%0) : (!quant.uniform<i8:f32, 2.000000e+00:10>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
