#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns for performing structural conversions of SCF operations.
#[mlir::op(
    "transform.apply_conversion_patterns.scf.structural_conversions",
    format = "attr-dict"
)]
pub struct ApplySCFStructuralConversionPatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_conversion_patterns_scf_structural_conversions_written {
            input: r#"func.func @f() {
  "transform.apply_conversion_patterns.scf.structural_conversions"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_conversion_patterns.scf.structural_conversions
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_conversion_patterns.scf.structural_conversions"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
