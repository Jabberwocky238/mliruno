#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Insert a workgroup barrier without memory fences.
///
/// Available on gfx9 and later but deprecated on gfx12+; see
/// `rocdl.s.barrier.signal` and `rocdl.s.barrier.wait` instead.
///
/// Example:
/// ```mlir
/// // Synchronize threads within a workgroup.
/// rocdl.s.barrier
/// ```
#[mlir::op("rocdl.s.barrier", format = "attr-dict")]
pub struct SBarrierOp<'a> {
}
