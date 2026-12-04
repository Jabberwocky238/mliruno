#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.barrier`: barrier construct
///
/// The barrier construct specifies an explicit barrier at the point at which
/// the construct appears.
#[mlir::op("omp.barrier", format = "attr-dict")]
pub struct BarrierOp<'a> {
}
