#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns that lower structured control flow ops to unstructured
/// control flow.
#[mlir::op(
    "transform.apply_conversion_patterns.scf.scf_to_control_flow",
    format = "attr-dict"
)]
pub struct ApplySCFToControlFlowPatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_conversion_patterns_scf_scf_to_control_flow_written {
            input: r#"func.func @f() {
  "transform.apply_conversion_patterns.scf.scf_to_control_flow"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_conversion_patterns.scf.scf_to_control_flow
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_conversion_patterns.scf.scf_to_control_flow"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
