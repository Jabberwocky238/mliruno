#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns to rewrite ops within the memref dialect.
///
/// - Converts `atomic_rmw` that cannot be lowered to a simple atomic op with
///   AtomicRMWOpLowering pattern, e.g. with "minf" or "maxf" attributes, to
///   `memref.generic_atomic_rmw` with the expanded code.
/// - Converts `memref.reshape` that has a target shape of a statically-known
///   size to `memref.reinterpret_cast`.
#[mlir::op(
    "transform.apply_patterns.memref.expand_ops",
    format = "attr-dict"
)]
pub struct ApplyExpandOpsPatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_memref_expand_ops_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.memref.expand_ops"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.memref.expand_ops
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.memref.expand_ops"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
