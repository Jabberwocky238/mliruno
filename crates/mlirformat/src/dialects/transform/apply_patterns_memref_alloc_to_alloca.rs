#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns to rewrite scoped dynamic allocation (`alloc`/`dealloc`
/// pairs) into automatic allocation (`alloca`) in the same scope, for memrefs
/// of static shape.
///
/// The `size_limit` attribute controls the maximum allocated memory (in bytes,
/// subject to data layout) for which the pattern applies.
#[mlir::op("transform.apply_patterns.memref.alloc_to_alloca", format = "(`size_limit` `(` $size_limit^ `)`)? attr-dict")]
pub struct ApplyAllocToAllocaOp<'a> {
    #[attr(int = "i64")]
    pub size_limit: Option<Attribute<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_memref_alloc_to_alloca_written {
            input: r#"func.func @f() {
  "transform.apply_patterns.memref.alloc_to_alloca"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    transform.apply_patterns.memref.alloc_to_alloca
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "transform.apply_patterns.memref.alloc_to_alloca"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
