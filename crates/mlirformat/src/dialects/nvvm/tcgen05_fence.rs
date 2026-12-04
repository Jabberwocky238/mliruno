#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.tcgen05.fence`: Tcgen05 fence operations
///
/// The `tcgen05.fence<before>` orders all prior async tcgen05 operations
/// with respect to the subsequent tcgen05 and execution ordering operations.
/// The `tcgen05.fence<after>` orders all subsequent async tcgen05 operations
/// with respect to the prior tcgen05 and execution ordering operations.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#tensorcore-5th-generation-instructions-tcgen05-fence)
#[mlir::op("nvvm.tcgen05.fence", format = "$kind attr-dict", traits(NVVMRequiresSM = [1002, 1012, 1102]), ods("kind" = C::DialectCases("nvvm.tcgen05_fence", Pick::OneOf(&["before", "after"]))))]
pub struct Tcgen05FenceOp<'a> {
    #[attr(dialect = "nvvm.tcgen05_fence")]
    pub kind: Attribute<'a>,
}
