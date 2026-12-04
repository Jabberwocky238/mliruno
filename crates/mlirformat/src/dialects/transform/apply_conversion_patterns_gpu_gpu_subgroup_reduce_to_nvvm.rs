#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns that convert GPU dialect ops related to wmma ops
/// to NVVM dialect ops.
/// These patterns require an "LLVMTypeConverter".
#[mlir::op(
    "transform.apply_conversion_patterns.gpu.gpu_subgroup_reduce_to_nvvm",
    format = "attr-dict"
)]
pub struct ApplyGPUSubgroupReduceToNVVMConversionPatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_conversion_patterns_gpu_gpu_subgroup_reduce_to_nvvm_written {
            input: r#"func.func @f() {
  "transform.apply_conversion_patterns.gpu.gpu_subgroup_reduce_to_nvvm"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_conversion_patterns.gpu.gpu_subgroup_reduce_to_nvvm
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_conversion_patterns.gpu.gpu_subgroup_reduce_to_nvvm"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
