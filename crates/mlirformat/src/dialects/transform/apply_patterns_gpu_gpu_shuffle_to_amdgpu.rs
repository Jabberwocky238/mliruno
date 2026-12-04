#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns that are tryin to promote `gpu.shuffle`s to specialized
/// AMDGPU intrinsics.
#[mlir::op("transform.apply_patterns.gpu.gpu_shuffle_to_amdgpu", format = "(`chipset` `=` $chipset^)? attr-dict")]
pub struct ApplyGPUPromoteShuffleToAMDGPUPatternsOp<'a> {
    pub chipset: Option<Attribute<'a>>,
}
