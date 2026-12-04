#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from quant.gen.rs ----

/// `quant.dcast`: Dequantize cast operation
///
/// Convert an input quantized value into its expressed floating-point value.
/// The dequantization process consists of the following steps:
///
/// ```text
/// def dequantize(quantizedValue: quantizedType) -> expressedType:
///     storedValue = reinterpretCast(quantizedValue, storageType)
///     storedValueFloat = convertIntToFloat(storedValue, expressedType)
///     zeroPointFloat = convertIntToFloat(zeroPoint, expressedType)
///     expressedValue = (storedValueFloat - zeroPointFloat) * scale
///     return expressedValue
/// ```
///
/// Here, `storageType`, `expressedType`, `scale`, and `zeroPoint` are obtained
/// from the corresponding parameters encoded in `quantizedType`. For
/// per-channel quantization, the appropriate `scale` and `zeroPoint` values
/// are used for each tensor element computation according to the channel the
/// element belongs to.
///
/// The numerical results produced by the algorithm above may vary depending on
/// the rounding methods used by `convertIntToFloat()`, subtraction (`-`), and
/// multiplication (`*`). This operation does not define specific rounding
/// methods; instead, it is the responsibility of a transform pipeline to
/// determine which rounding method to apply when this operation is broken down
/// into lower-level dialects.
///
/// The operation must satisfy the following syntactic constraints:
///
/// - Operand `input` must be a scalar or tensor of type `!quant.uniform`.
///
/// - The result type must be a floating-point scalar or tensor.
///
/// - The `expressedType` parameter of the `!quant.uniform` type of the input
///   must match the floating-point type of the result.
///
/// - The operand and result types must be both scalars or both tensors. If
///   tensors, they must be both ranked or both unranked. If ranked, both must
///   have the same shape, including matching static and dynamic dimensions.
///
/// - If the operand uses per-channel quantization, its `!quant.uniform` type
///   must adhere to the [Per-axis quantization
///   integrity](#per-axis-quantization-integrity) guidelines.
///
/// Examples:
///
/// ```text
/// // Dequantize a scalar quantized value
/// %result = quant.dcast %input : !quant.uniform<i8:f32, 2.0> to f32
///
/// // Dequantize a dynamically shaped tensor of quantized values
/// %result = quant.dcast %input : tensor<?x!quant.uniform<i8:f32, 2.0>> to tensor<?xf32>
///
/// // Dequantize an unranked tensor using per-axis quantization information
/// %result = quant.dcast %input : tensor<*x!quant.uniform<i8:f32:1, {2.0, 3.0}>> to tensor<*xf32>
/// ```
#[mlir::op(
    "quant.dcast",
    format = "$input attr-dict `:` type($input) `to` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types("result" = Tp::Or(&[
        Tp::AnyFloat,
        Tp::And(&[
            Tp::Tensor,
            Tp::Elem(&Tp::AnyFloat)
        ])
    ]))
)]
pub struct DequantizeCastOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept dcast_accept_0 {
            input: r#"!qalias = !quant.uniform<i8:f32, 1.0>
func.func @dcast_scalar(%arg0: !qalias) {
  %0 = quant.dcast %arg0 : !qalias to f32
  return
}
"#,
            custom: r#"module {
  func.func @dcast_scalar(%arg0: !quant.uniform<i8:f32, 1.000000e+00>) {
    %0 = quant.dcast %arg0 : !quant.uniform<i8:f32, 1.000000e+00> to f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!quant.uniform<i8:f32, 1.000000e+00>) -> (), sym_name = "dcast_scalar"}> ({
  ^bb0(%arg0: !quant.uniform<i8:f32, 1.000000e+00>):
    %0 = "quant.dcast"(%arg0) : (!quant.uniform<i8:f32, 1.000000e+00>) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dcast_accept_1 {
            input: r#"!qalias = !quant.uniform<i8:f32, 2.0:10>
func.func @dcast_per_layer_scalar(%arg0: !qalias) -> f32 {
  %0 = quant.dcast %arg0 : !qalias to f32
  return %0 : f32
}
"#,
            custom: r#"module {
  func.func @dcast_per_layer_scalar(%arg0: !quant.uniform<i8:f32, 2.000000e+00:10>) -> f32 {
    %0 = quant.dcast %arg0 : !quant.uniform<i8:f32, 2.000000e+00:10> to f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!quant.uniform<i8:f32, 2.000000e+00:10>) -> f32, sym_name = "dcast_per_layer_scalar"}> ({
  ^bb0(%arg0: !quant.uniform<i8:f32, 2.000000e+00:10>):
    %0 = "quant.dcast"(%arg0) : (!quant.uniform<i8:f32, 2.000000e+00:10>) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dcast_accept_2 {
            input: r#"!qalias = !quant.uniform<i8:f32, 1.0>
func.func @dcast_unranked(%arg0: tensor<*x!qalias>) {
  %0 = quant.dcast %arg0 : tensor<*x!qalias> to tensor<*xf32>
  return
}
"#,
            custom: r#"module {
  func.func @dcast_unranked(%arg0: tensor<*x!quant.uniform<i8:f32, 1.000000e+00>>) {
    %0 = quant.dcast %arg0 : tensor<*x!quant.uniform<i8:f32, 1.000000e+00>> to tensor<*xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<*x!quant.uniform<i8:f32, 1.000000e+00>>) -> (), sym_name = "dcast_unranked"}> ({
  ^bb0(%arg0: tensor<*x!quant.uniform<i8:f32, 1.000000e+00>>):
    %0 = "quant.dcast"(%arg0) : (tensor<*x!quant.uniform<i8:f32, 1.000000e+00>>) -> tensor<*xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
