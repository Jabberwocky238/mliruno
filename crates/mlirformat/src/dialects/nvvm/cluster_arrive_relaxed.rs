#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.cluster.arrive.relaxed`: Cluster Barrier Relaxed Arrive Op
///
/// The `cluster.arrive` can be used by the threads within the cluster for synchronization and
/// communication. The `cluster.arrive` instruction marks the warps' arrival at the barrier
/// without causing the executing thread to wait for other participating threads.
///
/// The `aligned` attribute, when provided, generates the .aligned version of the PTX instruction.
/// The .relaxed qualifier on `cluster.arrive` specifies that there are no memory
/// ordering and visibility guarantees provided for the memory accesses performed prior to
/// `cluster.arrive`.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-barrier-cluster)
#[mlir::op(
    "nvvm.cluster.arrive.relaxed",
    format = "attr-dict",
    traits(NVVMRequiresSM = [900]),
    ods("aligned" = C::Unit)
)]
pub struct ClusterArriveRelaxedOp<'a> {
    pub aligned: bool,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cluster_arrive_relaxed_written {
            input: r#"func.func @f() {
  "nvvm.cluster.arrive.relaxed"() : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    nvvm.cluster.arrive.relaxed
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "nvvm.cluster.arrive.relaxed"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cluster_arrive_relaxed_cover_0 {
            input: r#"func.func @llvm_nvvm_cluster_arrive_relaxed() {
  nvvm.cluster.arrive.relaxed
  nvvm.cluster.arrive.relaxed {aligned}
  llvm.return
}
"#,
            custom: r#"module {
  func.func @llvm_nvvm_cluster_arrive_relaxed() {
    nvvm.cluster.arrive.relaxed
    nvvm.cluster.arrive.relaxed {aligned}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "llvm_nvvm_cluster_arrive_relaxed"}> ({
    "nvvm.cluster.arrive.relaxed"() : () -> ()
    "nvvm.cluster.arrive.relaxed"() <{aligned}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
