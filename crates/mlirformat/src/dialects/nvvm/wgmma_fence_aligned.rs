#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Enforce an ordering of register accesses between warpgroup level matrix
/// multiplication and other operations.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#asynchronous-warpgroup-level-matrix-instructions-wgmma-fence)
#[mlir::op(
    "nvvm.wgmma.fence.aligned",
    format = "attr-dict",
    traits(NVVMRequiresSM = [903])
)]
pub struct WgmmaFenceAlignedOp<'a> {
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept wgmma_fence_aligned_accept_0 {
            input: r#"llvm.func @nvvm_wgmma_fence_aligned() {
  nvvm.wgmma.fence.aligned
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_wgmma_fence_aligned() {
    nvvm.wgmma.fence.aligned
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_wgmma_fence_aligned", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.wgmma.fence.aligned"() : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
