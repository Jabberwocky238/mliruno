#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Abs`: Absolute value operation.
///
/// Elementwise Absolute value operation. Input and Output types must match.
/// Integer element types are always interpreted as signed. The behaviour is
/// undefined if the input value is min_value<si32>.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_abs
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_abs
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.Abs %input1 : !spirv.arm.tensor<5x1x4x4xi32> -> !spirv.arm.tensor<5x1x4x4xi32>
/// %0 = spirv.Tosa.Abs %input1 : !spirv.arm.tensor<3x6x14x8xf16> -> !spirv.arm.tensor<3x6x14x8xf16>
/// ```
#[mlir::op("spirv.Tosa.Abs", format = "$input1 attr-dict `:` qualified(type($input1)) `->` qualified(type($output))", results(output), effects())]
pub struct TosaAbsOp<'a> {
    #[slot(output)]
    pub input1: ValueId,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_abs_doc {
            input: r#"spirv.ARM.Graph @g(%input1: !spirv.arm.tensor<5x1x4x4xi32>) -> !spirv.arm.tensor<5x1x4x4xi32> {
  %0 = spirv.Tosa.Abs %input1 : !spirv.arm.tensor<5x1x4x4xi32> -> !spirv.arm.tensor<5x1x4x4xi32>
  spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<5x1x4x4xi32>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<5x1x4x4xi32>) -> !spirv.arm.tensor<5x1x4x4xi32> {
    %0 = spirv.Tosa.Abs %arg0 : !spirv.arm.tensor<5x1x4x4xi32> -> !spirv.arm.tensor<5x1x4x4xi32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<5x1x4x4xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<5x1x4x4xi32>) -> !spirv.arm.tensor<5x1x4x4xi32>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<5x1x4x4xi32>):
    %0 = "spirv.Tosa.Abs"(%arg0) : (!spirv.arm.tensor<5x1x4x4xi32>) -> !spirv.arm.tensor<5x1x4x4xi32>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<5x1x4x4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
