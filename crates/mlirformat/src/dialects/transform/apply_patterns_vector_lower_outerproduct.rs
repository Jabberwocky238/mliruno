#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that the vector outerproduct operations should be lowered to
/// finer-grained vector primitives.
///
/// This is usually a late step that is run after bufferization as part of the
/// process of lowering to e.g. LLVM or NVVM.
#[mlir::op(
    "transform.apply_patterns.vector.lower_outerproduct",
    format = "attr-dict"
)]
pub struct ApplyLowerOuterProductPatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_vector_lower_outerproduct_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.vector.lower_outerproduct"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.vector.lower_outerproduct
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.vector.lower_outerproduct"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
