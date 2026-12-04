#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Insert a wave-level (subgroup) barrier. Synchronizes lanes within a
/// single wave/wavefront without any memory ordering guarantees.
///
/// Example:
/// ```mlir
/// rocdl.wave.barrier
/// ```
#[mlir::op("rocdl.wave.barrier", format = "attr-dict")]
pub struct WaveBarrierOp<'a> {
}
