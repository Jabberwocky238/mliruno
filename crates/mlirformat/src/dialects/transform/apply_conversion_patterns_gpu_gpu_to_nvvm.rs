#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns that convert GPU dialect ops to NVVM dialect ops. These
/// patterns require an "LLVMTypeConverter".
#[mlir::op(
    "transform.apply_conversion_patterns.gpu.gpu_to_nvvm",
    format = "attr-dict"
)]
pub struct ApplyGPUToNVVMConversionPatternsOp<'a> {
    #[attr(int = "i16", default = "1")]
    pub benefit: Option<Attribute<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_conversion_patterns_gpu_gpu_to_nvvm_written {
            input: r#"func.func @f() {
  "transform.apply_conversion_patterns.gpu.gpu_to_nvvm"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_conversion_patterns.gpu.gpu_to_nvvm
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_conversion_patterns.gpu.gpu_to_nvvm"() <{benefit = 1 : i16}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
