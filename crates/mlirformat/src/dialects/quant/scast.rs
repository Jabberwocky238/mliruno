#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `quant.scast`: Storage cast operation
///
/// Convert a value from a quantized type to the corresponding signless integer
/// storage type, or vice versa. This conversion simply involves a
/// reinterpretation of the input bits and does not involve any data
/// manipulation.
///
/// The following syntactic restrictions must be met:
///
/// - Operand `input` must be a scalar or tensor of a signless integer or
///   `!quant.uniform` type.
///
/// - The result must be a scalar or tensor of a signless integer or
///   `!quant.uniform` type.
///
/// - If the operand is a scalar or tensor of type integer, the result must be
///   a scalar or tensor of type `!quant.uniform`, and vice versa.
///
/// - The operand and result must be both scalars or both tensors. If tensors,
///   they must be both ranked or both unranked. If ranked, both must have the
///   same shape, including matching static and dynamic dimensions.
///
/// - The width of the `storageType` parameter of the quantized type of the
///   operand or result must match the width of the signless integer type of
///   the operand or result.
///
/// - If the operand or result uses per-channel quantization, its
///   `!quant.uniform` type must adhere to the [Per-axis quantization
///   integrity](#per-axis-quantization-integrity) guidelines.
///
/// Examples:
///
/// ```text
/// // Cast a scalar quantized value into its storage type
/// %result = quant.scast %input : !quant.uniform<i8:f32, 2.0> to i8
///
/// // Cast a dynamically shaped tensor of quantized values into their storage type
/// %result = quant.scast %input : tensor<?x!quant.uniform<i8:f32, 2.0>> to tensor<?xi8>
///
/// // Cast an unranked tensor of signless integers into a quantized type using
/// // per-channel quantization
/// %result = quant.scast %input : tensor<*xi8> to tensor<*x!quant.uniform<i8:f32:1, {2.0, 3.0}>>
/// ```
#[mlir::op(
    "quant.scast",
    format = "$input attr-dict `:` type($input) `to` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects()
)]
pub struct StorageCastOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept scast_accept_0 {
            input: r#"!qalias = !quant.uniform<i8:f32, 1.0>
func.func @scast_scalar(%arg0: i8) {
  %0 = quant.scast %arg0 : i8 to !qalias
  %1 = quant.scast %0 : !qalias to i8
  return
}
"#,
            custom: r#"module {
  func.func @scast_scalar(%arg0: i8) {
    %0 = quant.scast %arg0 : i8 to !quant.uniform<i8:f32, 1.000000e+00>
    %1 = quant.scast %0 : !quant.uniform<i8:f32, 1.000000e+00> to i8
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i8) -> (), sym_name = "scast_scalar"}> ({
  ^bb0(%arg0: i8):
    %0 = "quant.scast"(%arg0) : (i8) -> !quant.uniform<i8:f32, 1.000000e+00>
    %1 = "quant.scast"(%0) : (!quant.uniform<i8:f32, 1.000000e+00>) -> i8
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept scast_accept_1 {
            input: r#"!qalias = !quant.uniform<i8:f32, 1.0>
func.func @scast_unranked(%arg0: tensor<*xi8>) {
  %0 = quant.scast %arg0 : tensor<*xi8> to tensor<*x!qalias>
  %1 = quant.scast %0 : tensor<*x!qalias> to tensor<*xi8>
  return
}
"#,
            custom: r#"module {
  func.func @scast_unranked(%arg0: tensor<*xi8>) {
    %0 = quant.scast %arg0 : tensor<*xi8> to tensor<*x!quant.uniform<i8:f32, 1.000000e+00>>
    %1 = quant.scast %0 : tensor<*x!quant.uniform<i8:f32, 1.000000e+00>> to tensor<*xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<*xi8>) -> (), sym_name = "scast_unranked"}> ({
  ^bb0(%arg0: tensor<*xi8>):
    %0 = "quant.scast"(%arg0) : (tensor<*xi8>) -> tensor<*x!quant.uniform<i8:f32, 1.000000e+00>>
    %1 = "quant.scast"(%0) : (tensor<*x!quant.uniform<i8:f32, 1.000000e+00>>) -> tensor<*xi8>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept scast_accept_2 {
            input: r#"!qalias = !quant.uniform<i8:f32, 1.0>
func.func @scast_ranked(%arg0: tensor<2x?x4xi8>) {
  %0 = quant.scast %arg0 : tensor<2x?x4xi8> to tensor<2x?x4x!qalias>
  %1 = quant.scast %0 : tensor<2x?x4x!qalias> to tensor<2x?x4xi8>
  return
}
"#,
            custom: r#"module {
  func.func @scast_ranked(%arg0: tensor<2x?x4xi8>) {
    %0 = quant.scast %arg0 : tensor<2x?x4xi8> to tensor<2x?x4x!quant.uniform<i8:f32, 1.000000e+00>>
    %1 = quant.scast %0 : tensor<2x?x4x!quant.uniform<i8:f32, 1.000000e+00>> to tensor<2x?x4xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x?x4xi8>) -> (), sym_name = "scast_ranked"}> ({
  ^bb0(%arg0: tensor<2x?x4xi8>):
    %0 = "quant.scast"(%arg0) : (tensor<2x?x4xi8>) -> tensor<2x?x4x!quant.uniform<i8:f32, 1.000000e+00>>
    %1 = "quant.scast"(%0) : (tensor<2x?x4x!quant.uniform<i8:f32, 1.000000e+00>>) -> tensor<2x?x4xi8>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
