#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.loop.pipeline`: Applies software pipelining to the loop
///
/// Transforms the given loops one by one to achieve software pipelining for
/// each of them. That is, performs some amount of reads from memory before the
/// loop rather than inside the loop, the same amount of writes into memory
/// after the loop, and updates each iteration to read the data for a following
/// iteration rather than the current one.
///
/// The amount is specified by the attributes.
///
/// The values read and about to be stored are transferred as loop iteration
/// arguments. Currently supports memref and vector transfer operations as
/// memory reads/writes.
///
/// #### Return modes
///
/// This operation ignores non-scf::For ops and drops them in the return.
/// If all the operations referred to by the `target` PDLOperation pipeline
/// properly, the transform succeeds. Otherwise the transform produces a
/// silenceable failure.  The return handle points to only the subset of
/// successfully produced pipelined loops, which can be empty.
#[mlir::op("transform.loop.pipeline", format = "$target attr-dict `:` functional-type($target, $transformed)", results(transformed))]
pub struct LoopPipelineOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64", default = "1")]
    pub iteration_interval: Option<Attribute<'a>>,
    #[attr(int = "i64", default = "10")]
    pub read_latency: Option<Attribute<'a>>,
    #[dtype(strip = "transform.op")]
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}
