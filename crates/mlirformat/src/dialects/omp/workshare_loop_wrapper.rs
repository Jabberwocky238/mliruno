#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.workshare.loop_wrapper`: contains loop nests to be parallelized by workshare
///
/// This operation wraps a loop nest that is marked for dividing into units of
/// work by an encompassing omp.workshare operation.
#[mlir::op("omp.workshare.loop_wrapper", format = "$region attr-dict", traits(HasAncestor = WorkshareOp, HasRecursiveMemoryEffects, NoTerminator, SingleBlock))]
pub struct WorkshareLoopWrapperOp<'a> {
    pub region: RegionId,
}
