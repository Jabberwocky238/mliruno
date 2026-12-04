#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that vector.gather operations should be lowered to
/// finer-grained vector primitives.
#[mlir::op(
    "transform.apply_patterns.vector.lower_gather",
    format = "attr-dict"
)]
pub struct ApplyLowerGatherPatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_vector_lower_gather_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.vector.lower_gather"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.vector.lower_gather
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.vector.lower_gather"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
