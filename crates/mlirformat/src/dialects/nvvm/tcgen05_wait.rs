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
#[mlir::op("nvvm.tcgen05.wait", format = "$kind attr-dict", traits(NVVMRequiresSM = [1002, 1012, 1102]), ods("kind" = C::DialectCases("nvvm.tcgen05_wait", Pick::OneOf(&["load", "store"]))))]
pub struct Tcgen05WaitOp<'a> {
    #[attr(dialect = "nvvm.tcgen05_wait")]
    pub kind: Attribute<'a>,
}
