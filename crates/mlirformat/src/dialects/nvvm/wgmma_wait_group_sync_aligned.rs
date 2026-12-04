#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Signal the completion of a preceding warpgroup operation.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#asynchronous-warpgroup-level-matrix-instructions-wgmma-wait-group)
#[mlir::op(
    "nvvm.wgmma.wait.group.sync.aligned",
    format = "attr-dict $group",
    traits(NVVMRequiresSM = [903]),
    ods("group" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: None
    })
)]
pub struct WgmmaWaitGroupSyncOp<'a> {
    #[attr(int = "i64")]
    pub group: Attribute<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept wgmma_wait_group_sync_aligned_accept_0 {
            input: r#"llvm.func @nvvm_wgmma_wait_group_aligned() {
  nvvm.wgmma.wait.group.sync.aligned 0
  nvvm.wgmma.wait.group.sync.aligned 20
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_wgmma_wait_group_aligned() {
    nvvm.wgmma.wait.group.sync.aligned 0
    nvvm.wgmma.wait.group.sync.aligned 20
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_wgmma_wait_group_aligned", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.wgmma.wait.group.sync.aligned"() <{group = 0 : i64}> : () -> ()
    "nvvm.wgmma.wait.group.sync.aligned"() <{group = 20 : i64}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
