#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Commits all prior uncommitted warpgroup level matrix multiplication operations.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#asynchronous-warpgroup-level-matrix-instructions-wgmma-commit-group)
#[mlir::op(
    "nvvm.wgmma.commit.group.sync.aligned",
    format = "attr-dict",
    traits(NVVMRequiresSM = [903])
)]
pub struct WgmmaGroupSyncAlignedOp<'a> {
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept wgmma_commit_group_sync_aligned_accept_0 {
            input: r#"llvm.func @nvvm_wgmma_commit_group_aligned() {
  nvvm.wgmma.commit.group.sync.aligned
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_wgmma_commit_group_aligned() {
    nvvm.wgmma.commit.group.sync.aligned
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_wgmma_commit_group_aligned", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.wgmma.commit.group.sync.aligned"() : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
