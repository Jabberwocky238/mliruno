#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collect a set of leading one dimension removal patterns.
///
/// These patterns insert vector.shape_cast to remove leading one dimensions
/// to expose more canonical forms of read/write/insert/extract operations.
/// With them, there are more chances that we can cancel out extract-insert
/// pairs or forward write-read pairs.
#[mlir::op(
    "transform.apply_patterns.vector.cast_away_vector_leading_one_dim",
    format = "attr-dict"
)]
pub struct ApplyCastAwayVectorLeadingOneDimPatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_vector_cast_away_vector_leading_one_dim_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.vector.cast_away_vector_leading_one_dim"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.vector.cast_away_vector_leading_one_dim
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.vector.cast_away_vector_leading_one_dim"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
