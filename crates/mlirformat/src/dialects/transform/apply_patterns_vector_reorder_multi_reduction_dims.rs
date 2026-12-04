#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that vector multi_reduction-like operations should be
/// transformed such that all reduction dimensions become innermost or
/// outermost, depending on `lowering_strategy`.
///
/// This populates the patterns from
/// `populateVectorMultiReductionReorderPatterns`, i.e.:
/// * `InnerOuterDimReductionConversion`
#[mlir::op(
    "transform.apply_patterns.vector.reorder_multi_reduction_dims",
    format = "(`lowering_strategy` `=` $lowering_strategy^)? attr-dict"
)]
pub struct ApplyReorderMultiReductionPatternsOp<'a> {
    #[attr(int = "i32", default = "0")]
    pub lowering_strategy: Option<VectorMultiReductionLowering>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_vector_reorder_multi_reduction_dims_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.vector.reorder_multi_reduction_dims"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.vector.reorder_multi_reduction_dims
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.vector.reorder_multi_reduction_dims"() <{lowering_strategy = 0 : i32}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
