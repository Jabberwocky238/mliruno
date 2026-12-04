#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.tcgen05.relinquish_alloc_permit`: Tcgen05 Op to relinquish the right to allocate
///
/// The `tcgen05.relinquish_alloc_permit` Op specifies that the CTA
/// of the executing thread is relinquishing the right to allocate
/// Tensor Memory. So, it is illegal for a CTA to perform `tcgen05.alloc`
/// after any of its constituent threads execute `tcgen05.relinquish_alloc_permit`.
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#tcgen05-memory-alloc-manage-instructions)
#[mlir::op("nvvm.tcgen05.relinquish_alloc_permit", format = "attr-dict", traits(NVVMRequiresSM = [1002, 1012, 1102]), ods("group" = C::DialectCases("nvvm.cta_group", Pick::OneOf(&["cta_1", "cta_2"]))))]
pub struct Tcgen05RelinquishAllocPermitOp<'a> {
    #[attr(dialect = "nvvm.cta_group", default = "<cta_1>")]
    pub group: Option<Attribute<'a>>,
}
