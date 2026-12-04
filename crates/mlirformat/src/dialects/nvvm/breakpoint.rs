#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.breakpoint`: Breakpoint Op
///
/// Breakpoint suspends execution of the program for debugging.
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#miscellaneous-instructions-brkpt)
#[mlir::op(
    "nvvm.breakpoint",
    format = "attr-dict"
)]
pub struct Breakpoint<'a> {
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept breakpoint_accept_0 {
            input: r#"llvm.func @nvvm_breakpoint() {
  nvvm.breakpoint
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_breakpoint() {
    nvvm.breakpoint
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_breakpoint", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.breakpoint"() : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
