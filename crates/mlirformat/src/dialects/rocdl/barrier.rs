#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// An operation with the same expansion as HIP's __synchthreads();
///
/// **DEPRECATION NOTICE**: Use `gpu.barrier`, which will expand to these
/// operations, instead.
///
/// Example:
/// ```mlir
/// // Workgroup barrier with acquire/release fences.
/// rocdl.barrier
/// ```
#[mlir::op("rocdl.barrier", format = "attr-dict")]
pub struct BarrierOp<'a> {
}
