#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Signal the completion of a preceding warpgroup operation.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#asynchronous-warpgroup-level-matrix-instructions-wgmma-wait-group)
#[mlir::op("nvvm.wgmma.wait.group.sync.aligned", format = "attr-dict $group", traits(NVVMRequiresSM = [903]), ods("group" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }))]
pub struct WgmmaWaitGroupSyncOp<'a> {
    #[attr(int = "i64")]
    pub group: Attribute<'a>,
}
