#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that vector multi_reduction operations should be flattened from
/// more than 2-D to 2-D.
#[mlir::op(
    "transform.apply_patterns.vector.multi_reduction_flattening",
    format = "(`lowering_strategy` `=` $lowering_strategy^)? attr-dict"
)]
pub struct ApplyMultiReductionFlatteningPatternsOp<'a> {
    #[attr(int = "i32", default = "0")]
    pub lowering_strategy: Option<VectorMultiReductionLowering>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_vector_multi_reduction_flattening_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.vector.multi_reduction_flattening"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.vector.multi_reduction_flattening
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.vector.multi_reduction_flattening"() <{lowering_strategy = 0 : i32}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
