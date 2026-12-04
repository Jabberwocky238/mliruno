#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "nvvm.fence.sc.cluster",
    format = "attr-dict"
)]
pub struct FenceScClusterOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept fence_sc_cluster_written {
            input: r#"func.func @f() {
  "nvvm.fence.sc.cluster"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    nvvm.fence.sc.cluster
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "nvvm.fence.sc.cluster"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
