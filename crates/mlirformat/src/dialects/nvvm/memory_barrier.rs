#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.memory.barrier`: Memory barrier operation
///
/// `membar` operation guarantees that prior memory accesses requested by this
/// thread are performed at the specified `scope`, before later memory
/// operations requested by this thread following the membar instruction.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#parallel-synchronization-and-communication-instructions-membar)
#[mlir::op("nvvm.memory.barrier", format = "$scope attr-dict", ods("scope" = C::DialectCases("nvvm.mem_scope", Pick::OneOf(&["cta", "cluster", "gpu", "sys"]))))]
pub struct MembarOp<'a> {
    #[attr(dialect = "nvvm.mem_scope")]
    pub scope: Attribute<'a>,
}
