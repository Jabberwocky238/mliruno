#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects canonicalization patterns relevant to apply after tiling patterns.
#[mlir::op(
    "transform.apply_patterns.linalg.tiling_canonicalization",
    format = "attr-dict"
)]
pub struct ApplyTilingCanonicalizationPatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_linalg_tiling_canonicalization_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.linalg.tiling_canonicalization"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.linalg.tiling_canonicalization
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.linalg.tiling_canonicalization"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
