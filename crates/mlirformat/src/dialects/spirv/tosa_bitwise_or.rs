#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.BitwiseOr`: Bitwise OR operator.
///
/// Elementwise Bitwise OR of input1 and input2. Axis of size 1 will be
/// broadcast as necessary. Rank of input tensors must match. Integer element
/// types are always interpreted as signed.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_bitwise_or
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_bitwise_or
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.BitwiseOr %input1, %input2 : !spirv.arm.tensor<11x30x23xi32>, !spirv.arm.tensor<1x30x23xi32> -> !spirv.arm.tensor<11x30x23xi32>
/// ```
#[mlir::op("spirv.Tosa.BitwiseOr", format = "$input1 `,` $input2 attr-dict `:` qualified(type($input1)) `,` qualified(type($input2)) `->` qualified(type($output))", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct TosaBitwiseOrOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    pub input1_ty: Type<'a>,
    pub input2_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_bitwiseor_doc {
            input: r#"spirv.ARM.Graph @g(%input1: !spirv.arm.tensor<11x30x23xi32>, %input2: !spirv.arm.tensor<1x30x23xi32>) -> !spirv.arm.tensor<11x30x23xi32> {
  %0 = spirv.Tosa.BitwiseOr %input1, %input2 : !spirv.arm.tensor<11x30x23xi32>, !spirv.arm.tensor<1x30x23xi32> -> !spirv.arm.tensor<11x30x23xi32>
  spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<11x30x23xi32>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<11x30x23xi32>, %arg1: !spirv.arm.tensor<1x30x23xi32>) -> !spirv.arm.tensor<11x30x23xi32> {
    %0 = spirv.Tosa.BitwiseOr %arg0, %arg1 : !spirv.arm.tensor<11x30x23xi32>, !spirv.arm.tensor<1x30x23xi32> -> !spirv.arm.tensor<11x30x23xi32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<11x30x23xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<11x30x23xi32>, !spirv.arm.tensor<1x30x23xi32>) -> !spirv.arm.tensor<11x30x23xi32>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<11x30x23xi32>, %arg1: !spirv.arm.tensor<1x30x23xi32>):
    %0 = "spirv.Tosa.BitwiseOr"(%arg0, %arg1) : (!spirv.arm.tensor<11x30x23xi32>, !spirv.arm.tensor<1x30x23xi32>) -> !spirv.arm.tensor<11x30x23xi32>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<11x30x23xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
