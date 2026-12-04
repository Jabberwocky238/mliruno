#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns for folding memref aliasing ops (memref.subview) into
/// consumer load/store ops (affine.load, memref.load, nvgpu.ldmatrix,
/// vector.load, vector.transfer_read, affine.store, memref.store, etc.) and
/// other ops (e.g., memref.subview).
#[mlir::op(
    "transform.apply_patterns.memref.fold_memref_alias_ops",
    format = "attr-dict"
)]
pub struct ApplyFoldMemrefAliasOpsPatternsOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_memref_fold_memref_alias_ops_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.memref.fold_memref_alias_ops"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.memref.fold_memref_alias_ops
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.memref.fold_memref_alias_ops"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
