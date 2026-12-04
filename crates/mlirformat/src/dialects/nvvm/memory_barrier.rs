#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.memory.barrier`: Memory barrier operation
///
/// `membar` operation guarantees that prior memory accesses requested by this
/// thread are performed at the specified `scope`, before later memory
/// operations requested by this thread following the membar instruction.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#parallel-synchronization-and-communication-instructions-membar)
#[mlir::op(
    "nvvm.memory.barrier",
    format = "$scope attr-dict",
    ods("scope" = C::DialectCases(
        "nvvm.mem_scope",
        Pick::OneOf(&[
            "cta",
            "cluster",
            "gpu",
            "sys"
        ])
    ))
)]
pub struct MembarOp<'a> {
    #[attr(dialect = "nvvm.mem_scope")]
    pub scope: Attribute<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept memory_barrier_accept_0 {
            input: r#"llvm.func @memorybarrier() {
  nvvm.memory.barrier #nvvm.mem_scope<cta>
  nvvm.memory.barrier #nvvm.mem_scope<cluster>
  nvvm.memory.barrier #nvvm.mem_scope<gpu>
  nvvm.memory.barrier #nvvm.mem_scope<sys>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @memorybarrier() {
    nvvm.memory.barrier <cta>
    nvvm.memory.barrier <cluster>
    nvvm.memory.barrier <gpu>
    nvvm.memory.barrier <sys>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "memorybarrier", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.memory.barrier"() <{scope = #nvvm.mem_scope<cta>}> : () -> ()
    "nvvm.memory.barrier"() <{scope = #nvvm.mem_scope<cluster>}> : () -> ()
    "nvvm.memory.barrier"() <{scope = #nvvm.mem_scope<gpu>}> : () -> ()
    "nvvm.memory.barrier"() <{scope = #nvvm.mem_scope<sys>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
