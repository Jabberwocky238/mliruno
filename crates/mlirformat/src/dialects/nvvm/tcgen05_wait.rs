#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.tcgen05.wait`: Tcgen05 wait operations
///
/// The `tcgen05.wait<load>` causes the executing thread to block until
/// all prior `tcgen05.ld` operations issued by the executing thread
/// have completed. Similarly, the `tcgen05.wait<store>` causes the executing
/// thread to block until all prior `tcgen05.st` operations issued by the
/// executing thread have completed.
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#tcgen05-instructions-tcgen05-wait)
#[mlir::op(
    "nvvm.tcgen05.wait",
    format = "$kind attr-dict",
    traits(NVVMRequiresSM = [
        1002,
        1012,
        1102
    ]),
    ods("kind" = C::DialectCases(
        "nvvm.tcgen05_wait",
        Pick::OneOf(&[
            "load",
            "store"
        ])
    ))
)]
pub struct Tcgen05WaitOp<'a> {
    #[attr(dialect = "nvvm.tcgen05_wait")]
    pub kind: Attribute<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tcgen05_wait_accept_0 {
            input: r#"llvm.func @llvm_nvvm_tcgen05_fence() {
  nvvm.tcgen05.fence #nvvm.tcgen05_fence<before>

  nvvm.tcgen05.fence #nvvm.tcgen05_fence<after>

  llvm.return
}

llvm.func @llvm_nvvm_tcgen05_wait() {
  nvvm.tcgen05.wait #nvvm.tcgen05_wait<load>

  nvvm.tcgen05.wait #nvvm.tcgen05_wait<store>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @llvm_nvvm_tcgen05_fence() {
    nvvm.tcgen05.fence <before>
    nvvm.tcgen05.fence <after>
    llvm.return
  }
  llvm.func @llvm_nvvm_tcgen05_wait() {
    nvvm.tcgen05.wait <load>
    nvvm.tcgen05.wait <store>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_tcgen05_fence", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.tcgen05.fence"() <{kind = #nvvm.tcgen05_fence<before>}> : () -> ()
    "nvvm.tcgen05.fence"() <{kind = #nvvm.tcgen05_fence<after>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_tcgen05_wait", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.tcgen05.wait"() <{kind = #nvvm.tcgen05_wait<load>}> : () -> ()
    "nvvm.tcgen05.wait"() <{kind = #nvvm.tcgen05_wait<store>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
