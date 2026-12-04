#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that vector multi_reduction operations should be unrolled.
/// 1-D multi_reductions are converted directly to vector.reduction.
/// 2-D multi_reductions are unrolled into either a sequence of
/// vector.reduction ops (innerreduction) or element-wise arith ops
/// (innerparallel).
///
/// This populates the patterns from
/// `populateVectorMultiReductionUnrollingPatterns`, i.e.:
/// * `OneDimMultiReductionToReduction`
/// * `TwoDimMultiReductionToReduction` (innerreduction)
/// * `TwoDimMultiReductionToElementWise` (innerparallel)
#[mlir::op(
    "transform.apply_patterns.vector.multi_reduction_unrolling",
    format = "(`lowering_strategy` `=` $lowering_strategy^)? attr-dict"
)]
pub struct ApplyMultiReductionUnrollingPatternsOp<'a> {
    #[attr(int = "i32", default = "0")]
    pub lowering_strategy: Option<VectorMultiReductionLowering>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_vector_multi_reduction_unrolling_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.vector.multi_reduction_unrolling"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.vector.multi_reduction_unrolling
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.vector.multi_reduction_unrolling"() <{lowering_strategy = 0 : i32}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
