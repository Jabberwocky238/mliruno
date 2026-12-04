//! The pattern descriptors of the GPU transform extension (GPUTransformOps.cpp)

use mlirformat::interfaces::transform_interfaces::PatternDescriptorOpInterface;
use mlirformat::interfaces::types::TransformState;
use mlirformat::interfaces::Implementations;
use mlirformat::transform::{ApplyGPUPromoteShuffleToAMDGPUPatternsOp, ApplyGPURewritePatternsOp, ApplyUnrollVectorsSubgroupMmaOp, EliminateBarriersOp};
use mlirformat::{Attribute, OpId};

use crate::{AmdChipset, Body, BodyCx, GpuPromoteShuffleToPermlane, GpuBarrierElimination, GpuPromoteShuffleToSwizzle, GpuRewrite, PatternSet, VectorUnroll};

pub(super) fn implement(i: &mut Implementations) {
    mlirformat::implement!(i, BodyCx, ApplyGPURewritePatternsOp: PatternDescriptorOpInterface);
    mlirformat::implement!(i, BodyCx, ApplyGPUPromoteShuffleToAMDGPUPatternsOp: PatternDescriptorOpInterface);
    mlirformat::implement!(i, BodyCx, ApplyUnrollVectorsSubgroupMmaOp: PatternDescriptorOpInterface);
    mlirformat::implement!(i, BodyCx, EliminateBarriersOp: PatternDescriptorOpInterface);
}

/// `transform.apply_patterns.gpu.eliminate_barriers`: `populateGpuEliminateBarriersPatterns`
impl<'a> PatternDescriptorOpInterface<'a, BodyCx> for EliminateBarriersOp<'a> {
    fn populate_patterns(&self, _: &Body<'a>, _: OpId, patterns: &mut PatternSet) {
        GpuBarrierElimination::patterns(patterns);
    }

    fn populate_patterns_with_state(&self, b: &Body<'a>, op: OpId, patterns: &mut PatternSet, _: &mut TransformState<'a>) {
        self.populate_patterns(b, op, patterns);
    }
}

/// `transform.apply_patterns.gpu.unroll_vectors_subgroup_mma`: vector unrolling to the native
/// sizes of subgroup MMA ops of `[m, n, k]`
impl<'a> PatternDescriptorOpInterface<'a, BodyCx> for ApplyUnrollVectorsSubgroupMmaOp<'a> {
    fn populate_patterns(&self, _: &Body<'a>, _: OpId, patterns: &mut PatternSet) {
        let int = |a: &Attribute<'_>| a.int().unwrap_or(0) as i64;
        VectorUnroll::SubgroupMma { m: int(&self.m), n: int(&self.n), k: int(&self.k) }.patterns(patterns);
    }

    fn populate_patterns_with_state(&self, b: &Body<'a>, op: OpId, patterns: &mut PatternSet, _: &mut TransformState<'a>) {
        self.populate_patterns(b, op, patterns);
    }
}

/// `transform.apply_patterns.gpu.gpu_rewrite_patterns`: `populateGpuRewritePatterns`
impl<'a> PatternDescriptorOpInterface<'a, BodyCx> for ApplyGPURewritePatternsOp<'a> {
    fn populate_patterns(&self, _: &Body<'a>, _: OpId, patterns: &mut PatternSet) {
        GpuRewrite::patterns(patterns);
    }

    fn populate_patterns_with_state(&self, b: &Body<'a>, op: OpId, patterns: &mut PatternSet, _: &mut TransformState<'a>) {
        self.populate_patterns(b, op, patterns);
    }
}

/// `transform.apply_patterns.gpu.gpu_shuffle_to_amdgpu`: `populateGpuPromoteShuffleToAMDGPUPatterns`,
/// the permlane promotion only from gfx950 on
impl<'a> PatternDescriptorOpInterface<'a, BodyCx> for ApplyGPUPromoteShuffleToAMDGPUPatternsOp<'a> {
    fn populate_patterns(&self, _: &Body<'a>, _: OpId, patterns: &mut PatternSet) {
        GpuPromoteShuffleToSwizzle::patterns(patterns);
        let chipset = match &self.chipset {
            Some(Attribute::Str { lit, .. }) => AmdChipset::try_from(&**lit).ok(),
            _ => None,
        };
        if chipset.is_some_and(|c| c >= AmdChipset::new(9, 5, 0)) {
            GpuPromoteShuffleToPermlane::patterns(patterns);
        }
    }

    fn populate_patterns_with_state(&self, b: &Body<'a>, op: OpId, patterns: &mut PatternSet, _: &mut TransformState<'a>) {
        self.populate_patterns(b, op, patterns);
    }
}
