#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Op waits for completion of the most recent bulk async-groups.
///
/// The `$group` operand tells waiting has to be done until for $group or fewer
/// of the most recent bulk async-groups. If `$group` is 0, the op wait until
/// all the most recent bulk async-groups have completed.
///
/// The `$read` indicates that the waiting has to be done until all the bulk
/// async operations in the specified bulk async-group have completed reading
/// from their source locations.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cp-async-bulk-wait-group)
#[mlir::op("nvvm.cp.async.bulk.wait_group", format = "$group attr-dict", traits(NVVMRequiresSM = [900]), ods("read" = C::Unit))]
pub struct CpAsyncBulkWaitGroupOp<'a> {
    #[attr(int = "i32")]
    pub group: Attribute<'a>,
    pub read: bool,
}
