#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.cluster.wait`: Cluster Barrier Wait Op
///
/// The `cluster.wait` causes the executing thread to wait for all non-exited threads
/// of the cluster to perform `cluster.arrive`. The `aligned` attribute, when provided,
/// generates the .aligned version of the PTX instruction.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-barrier-cluster)
#[mlir::op(
    "nvvm.cluster.wait",
    format = "attr-dict",
    traits(NVVMRequiresSM = [900]),
    ods("aligned" = C::Unit)
)]
pub struct ClusterWaitOp<'a> {
    pub aligned: bool,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cluster_wait_written {
            input: r#"func.func @f() {
  "nvvm.cluster.wait"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    nvvm.cluster.wait
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "nvvm.cluster.wait"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cluster_wait_cover_0 {
            input: r#"func.func @llvm_nvvm_cluster_wait() {
  nvvm.cluster.wait
  nvvm.cluster.wait {aligned}
  llvm.return
}
"#,
            custom: r#"module {
  func.func @llvm_nvvm_cluster_wait() {
    nvvm.cluster.wait
    nvvm.cluster.wait {aligned}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "llvm_nvvm_cluster_wait"}> ({
    "nvvm.cluster.wait"() : () -> ()
    "nvvm.cluster.wait"() <{aligned}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
