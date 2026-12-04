#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.LogicalNot`: Logical NOT operator.
///
/// Elementwise Logical NOT of input. Input and Output types must match.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_logical_not
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_logical_not
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.LogicalNot %input1 : !spirv.arm.tensor<54x26x10xi1> -> !spirv.arm.tensor<54x26x10xi1>
/// ```
#[mlir::op("spirv.Tosa.LogicalNot", format = "$input1 attr-dict `:` qualified(type($input1)) `->` qualified(type($output))", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct TosaLogicalNotOp<'a> {
    #[slot(output)]
    pub input1: ValueId,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_logicalnot_doc {
            input: r#"spirv.ARM.Graph @g(%input1: !spirv.arm.tensor<54x26x10xi1>) -> !spirv.arm.tensor<54x26x10xi1> {
  %0 = spirv.Tosa.LogicalNot %input1 : !spirv.arm.tensor<54x26x10xi1> -> !spirv.arm.tensor<54x26x10xi1>
  spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<54x26x10xi1>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<54x26x10xi1>) -> !spirv.arm.tensor<54x26x10xi1> {
    %0 = spirv.Tosa.LogicalNot %arg0 : !spirv.arm.tensor<54x26x10xi1> -> !spirv.arm.tensor<54x26x10xi1>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<54x26x10xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<54x26x10xi1>) -> !spirv.arm.tensor<54x26x10xi1>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<54x26x10xi1>):
    %0 = "spirv.Tosa.LogicalNot"(%arg0) : (!spirv.arm.tensor<54x26x10xi1>) -> !spirv.arm.tensor<54x26x10xi1>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<54x26x10xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
