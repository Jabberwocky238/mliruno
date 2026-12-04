#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that reassociative reshapes (tensor.collapse_shape /
/// tensor.expand_shape) should be folded with inverse rank expansions / rank
/// reductions (via tensor.insert_slice / tensor.extract_slice).
#[mlir::op(
    "transform.apply_patterns.tensor.reassociative_reshape_folding",
    format = "attr-dict"
)]
pub struct ApplyReassociativeReshapeFoldingPatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_tensor_reassociative_reshape_folding_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.tensor.reassociative_reshape_folding"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.tensor.reassociative_reshape_folding
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.tensor.reassociative_reshape_folding"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
