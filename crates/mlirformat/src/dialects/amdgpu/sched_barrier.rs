#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.sched_barrier`: Barrier that limits the backend scheduler of instruction movement
///
/// `amdgpu.sched_barrier` serves as a barrier that could be
/// configured to restrict movements of instructions through it as
/// defined by the ROCDL scheduling group mask enum.
#[mlir::op("amdgpu.sched_barrier", format = "`allow` `=` $opts attr-dict", ods("opts" = C::Dialect("rocdl.sched_group_mask")))]
pub struct SchedBarrierOp<'a> {
    #[attr(dialect = "rocdl<sched_group_mask")]
    pub opts: Attribute<'a>,
}
