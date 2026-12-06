//! scf 方言的变换 op（`transform.scf.*` 与 `transform.apply_patterns.scf.*` 等）

#[allow(unused_imports)]
use super::*;

mod apply_conversion_patterns_scf_scf_to_control_flow;
mod apply_conversion_patterns_scf_structural_conversions;
mod apply_patterns_scf_for_loop_canonicalization;
mod loop_coalesce;
mod loop_coalesce_nested;
mod loop_forall_to_for;
mod loop_forall_to_parallel;
mod loop_fuse_sibling;
mod loop_outline;
mod loop_parallel_for_to_nested_fors;
mod loop_peel;
mod loop_pipeline;
mod loop_promote_if_one_iteration;
mod loop_unroll;
mod loop_unroll_and_jam;
mod take_assumed_branch;

pub use apply_conversion_patterns_scf_scf_to_control_flow::ApplySCFToControlFlowPatternsOp;
pub use apply_conversion_patterns_scf_structural_conversions::ApplySCFStructuralConversionPatternsOp;
pub use apply_patterns_scf_for_loop_canonicalization::ApplyForLoopCanonicalizationPatternsOp;
pub use loop_coalesce::LoopCoalesceOp;
pub use loop_coalesce_nested::LoopCoalesceNestedOp;
pub use loop_forall_to_for::ForallToForOp;
pub use loop_forall_to_parallel::ForallToParallelOp;
pub use loop_fuse_sibling::LoopFuseSiblingOp;
pub use loop_outline::LoopOutlineOp;
pub use loop_parallel_for_to_nested_fors::ParallelForToNestedForOps;
pub use loop_peel::LoopPeelOp;
pub use loop_pipeline::LoopPipelineOp;
pub use loop_promote_if_one_iteration::LoopPromoteIfOneIterationOp;
pub use loop_unroll::LoopUnrollOp;
pub use loop_unroll_and_jam::LoopUnrollAndJamOp;
pub use take_assumed_branch::TakeAssumedBranchOp;
