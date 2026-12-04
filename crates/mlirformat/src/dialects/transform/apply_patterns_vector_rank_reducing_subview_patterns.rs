#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Apply opt-in vector transfer permutation patterns that include:
///   - TransferReadDropUnitDimsPattern
///   - TransferWriteDropUnitDimsPattern
///
/// These patterns have the effect of rewriting a vector.transfer with unit
/// dimensions into a rank-reduced version thanks to subview operations.
/// This is complemented by shape_cast folding patterns.
#[mlir::op(
    "transform.apply_patterns.vector.rank_reducing_subview_patterns",
    format = "attr-dict"
)]
pub struct ApplyRankReducingSubviewPatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_vector_rank_reducing_subview_patterns_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.vector.rank_reducing_subview_patterns"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.vector.rank_reducing_subview_patterns
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.vector.rank_reducing_subview_patterns"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
