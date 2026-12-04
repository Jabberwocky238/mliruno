#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that vector.scan operations should be lowered to
/// finer-grained vector primitives.
#[mlir::op(
    "transform.apply_patterns.vector.lower_scan",
    format = "attr-dict"
)]
pub struct ApplyLowerScanPatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_vector_lower_scan_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.vector.lower_scan"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.vector.lower_scan
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.vector.lower_scan"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
