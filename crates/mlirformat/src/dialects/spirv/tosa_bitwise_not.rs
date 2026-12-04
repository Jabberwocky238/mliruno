#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.BitwiseNot`: Bitwise NOT operator.
///
/// Elementwise Bitwise NOT of input tensor. Input and Output types must match.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_bitwise_not
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_bitwise_not
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.BitwiseNot %input1 : !spirv.arm.tensor<12x56x50xi32> -> !spirv.arm.tensor<12x56x50xi32>
/// ```
#[mlir::op("spirv.Tosa.BitwiseNot", format = "$input1 attr-dict `:` qualified(type($input1)) `->` qualified(type($output))", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct TosaBitwiseNotOp<'a> {
    #[slot(output)]
    pub input1: ValueId,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_bitwisenot_doc {
            input: r#"spirv.ARM.Graph @g(%input1: !spirv.arm.tensor<12x56x50xi32>) -> !spirv.arm.tensor<12x56x50xi32> {
  %0 = spirv.Tosa.BitwiseNot %input1 : !spirv.arm.tensor<12x56x50xi32> -> !spirv.arm.tensor<12x56x50xi32>
  spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<12x56x50xi32>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<12x56x50xi32>) -> !spirv.arm.tensor<12x56x50xi32> {
    %0 = spirv.Tosa.BitwiseNot %arg0 : !spirv.arm.tensor<12x56x50xi32> -> !spirv.arm.tensor<12x56x50xi32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<12x56x50xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<12x56x50xi32>) -> !spirv.arm.tensor<12x56x50xi32>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<12x56x50xi32>):
    %0 = "spirv.Tosa.BitwiseNot"(%arg0) : (!spirv.arm.tensor<12x56x50xi32>) -> !spirv.arm.tensor<12x56x50xi32>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<12x56x50xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
