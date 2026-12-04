#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.cluster.arrive`: Cluster Barrier Arrive Op
///
/// The `cluster.arrive` can be used by the threads within the cluster for synchronization and
/// communication. The `cluster.arrive` instruction marks the warps' arrival at the barrier
/// without causing the executing thread to wait for other participating threads.
///
/// The `aligned` attribute, when provided, generates the .aligned version of the PTX instruction.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-barrier-cluster)
#[mlir::op(
    "nvvm.cluster.arrive",
    format = "attr-dict",
    ods("aligned" = C::Unit)
)]
pub struct ClusterArriveOp<'a> {
    pub aligned: bool,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cluster_arrive_written {
            input: r#"func.func @f() {
  "nvvm.cluster.arrive"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    nvvm.cluster.arrive
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "nvvm.cluster.arrive"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cluster_arrive_cover_0 {
            input: r#"func.func @llvm_nvvm_cluster_arrive() {
  nvvm.cluster.arrive
  nvvm.cluster.arrive {aligned}
  llvm.return
}
"#,
            custom: r#"module {
  func.func @llvm_nvvm_cluster_arrive() {
    nvvm.cluster.arrive
    nvvm.cluster.arrive {aligned}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "llvm_nvvm_cluster_arrive"}> ({
    "nvvm.cluster.arrive"() : () -> ()
    "nvvm.cluster.arrive"() <{aligned}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
