#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "nvvm.cp.async.commit.group",
    format = "attr-dict"
)]
pub struct CpAsyncCommitGroupOp<'a> {
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cp_async_commit_group_written {
            input: r#"func.func @f() {
  "nvvm.cp.async.commit.group"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    nvvm.cp.async.commit.group
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "nvvm.cp.async.commit.group"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
