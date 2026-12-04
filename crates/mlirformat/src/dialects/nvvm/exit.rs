#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.exit`: Exit Op
///
/// Ends execution of a thread.
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#control-flow-instructions-exit)
#[mlir::op(
    "nvvm.exit",
    format = "attr-dict"
)]
pub struct Exit<'a> {
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept exit_accept_0 {
            input: r#"llvm.func @nvvm_exit() {
  nvvm.exit
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_exit() {
    nvvm.exit
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_exit", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.exit"() : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
