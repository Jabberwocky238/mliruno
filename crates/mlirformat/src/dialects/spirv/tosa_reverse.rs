#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Reverse`: Reverse operator.
///
/// Returns a tensor with the same type/values as the input, with the data
/// reversed along the given axis. No data conversion happens during a reverse
/// operation.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_reverse
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_reverse
///
/// #### Example:
/// ```mlir
/// %1 = spirv.Tosa.Reverse axis = 2, %input1 : !spirv.arm.tensor<20x5x28x31xi32> -> !spirv.arm.tensor<20x5x28x31xi32>
/// %1 = spirv.Tosa.Reverse axis = 1, %input1 : !spirv.arm.tensor<21x34x47xf32> -> !spirv.arm.tensor<21x34x47xf32>
/// ```
#[mlir::op("spirv.Tosa.Reverse", format = "`axis` `=` $axis `,` $input1 attr-dict `:` qualified(type($input1)) `->` qualified(type($output))", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct TosaReverseOp<'a> {
    #[slot(output)]
    pub input1: ValueId,
    #[attr(int = "i32")]
    pub axis: Attribute<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_reverse_doc {
            input: r#"spirv.ARM.Graph @g(%input1: !spirv.arm.tensor<20x5x28x31xi32>) -> !spirv.arm.tensor<20x5x28x31xi32> {
  %1 = spirv.Tosa.Reverse axis = 2, %input1 : !spirv.arm.tensor<20x5x28x31xi32> -> !spirv.arm.tensor<20x5x28x31xi32>
  spirv.ARM.GraphOutputs %1 : !spirv.arm.tensor<20x5x28x31xi32>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<20x5x28x31xi32>) -> !spirv.arm.tensor<20x5x28x31xi32> {
    %0 = spirv.Tosa.Reverse axis = 2, %arg0 : !spirv.arm.tensor<20x5x28x31xi32> -> !spirv.arm.tensor<20x5x28x31xi32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<20x5x28x31xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<20x5x28x31xi32>) -> !spirv.arm.tensor<20x5x28x31xi32>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<20x5x28x31xi32>):
    %0 = "spirv.Tosa.Reverse"(%arg0) <{axis = 2 : i32}> : (!spirv.arm.tensor<20x5x28x31xi32>) -> !spirv.arm.tensor<20x5x28x31xi32>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<20x5x28x31xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
