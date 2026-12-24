//! 通用变换（不属于某个方言）

mod normalize_memrefs;
mod flatten_memrefs;
mod fold_tensor_subset_ops;
#[cfg(feature = "dialect-aarch64")]
mod aarch64_regalloc;
mod lower_vector_mask;
mod vector_multi_reduction;
mod vector_shuffle_tree;
mod lift_cf_to_scf;
mod affine_expand_index;
mod affine_simplify_bounds;
mod scf_parallel_tiling;
mod affine_licm;
mod affine_loop_normalize;
mod affine_loop_unroll;
mod control_flow_sink;
mod duplicate_function_elimination;
mod scf_for_peeling;
mod shape_to_shape;
mod set_llvm_data_layout;
mod scf_loop_specialization;
mod affine_fold_alias;
mod fold_memref_alias;
mod affine_vectorize;
mod canonicalize;
mod cse;
mod trivial_dce;
mod block_dominance;
mod buffer_loop_hoisting;
mod buffer_results_to_out_params;
mod drop_equivalent_buffer_results;
mod empty_tensor_to_alloc_tensor;
mod buffer_dealloc_simplify;
mod expand_realloc;
mod scf_for_to_while;
mod scf_forall_lower;
mod static_memory_planner;
mod inline;
mod licm;
mod lower_deallocations;
mod linalg_fold_elementwise;
mod linalg_fold_unit_dims;
mod promote_buffers;
mod resolve_dims;
mod remove_dead_values;
mod scf_for_canon;
mod linalg_fuse;
mod linalg_block_pack_matmul;
mod linalg_generalize;
mod linalg_inline_scalar;
mod linalg_morph;
mod math_expand;
mod move_definitions;
mod one_shot_bufferize;
mod sccp;
mod mem2reg;
mod sroa;
mod machine;
pub(crate) use machine::fixed_register;
mod block_freq;
mod pre_regalloc;
mod target_pass;
mod regalloc;
mod regalloc_prog;
#[cfg(feature = "dialect-riscv")]
mod riscv_pool;
#[cfg(feature = "dialect-riscv")]
mod riscv_regalloc;
#[cfg(feature = "dialect-riscv")]
mod riscv_sched;
#[cfg(feature = "dialect-aarch64")]
mod aarch64_ext_elim;
#[cfg(feature = "dialect-x86")]
mod x86_ext_elim;
#[cfg(feature = "dialect-aarch64")]
mod aarch64_post_ra;
#[cfg(feature = "dialect-aarch64")]
mod aarch64_sched;
mod sched;
mod simplify_regions;
mod float_widening;
mod linalg_to_loops;
mod math_fusion;
mod simplify_depthwise_conv;
mod memref_expand;
mod optimize_allocation_liveness;
mod reify_result_shapes;
mod elide_reinterpret_cast;
mod int_range_opts;
mod ownership_dealloc;
mod runtime_verification;
mod scalarize_single_element_return;
mod symbol_dce;
#[cfg(test)]
mod test_simplify_regions;
mod verifier;
#[cfg(feature = "dialect-x86")]
mod x86_regalloc;
#[cfg(feature = "dialect-x86")]
mod x86_sched;

pub use pre_regalloc::PreRegAlloc;
pub use target_pass::{DeadSlotElim, PostRaForward, RegAllocOnly};
pub use normalize_memrefs::NormalizeMemRefs;
pub use flatten_memrefs::FlattenMemRefs;
pub use fold_tensor_subset_ops::FoldTensorSubsetOps;
#[cfg(feature = "dialect-aarch64")]
pub use aarch64_regalloc::Aarch64RegAlloc;
#[cfg(feature = "dialect-x86")]
pub use x86_regalloc::X86RegAlloc;
#[cfg(feature = "dialect-x86")]
pub use x86_sched::X86Sched;
pub use canonicalize::Canonicalize;
pub use cse::CommonSubexpressionElimination;
pub use trivial_dce::TrivialDeadCodeElimination;
pub use verifier::{Verifier, VerifyError};
pub use buffer_loop_hoisting::{BufferHoisting, BufferLoopHoisting};
pub use buffer_results_to_out_params::BufferResultsToOutParams;
pub use drop_equivalent_buffer_results::DropEquivalentBufferResults;
pub use empty_tensor_to_alloc_tensor::EmptyTensorToAllocTensor;
pub use buffer_dealloc_simplify::BufferDeallocationSimplification;
pub use expand_realloc::ExpandRealloc;
pub use scf_for_to_while::ForToWhileLoop;
pub use scf_forall_lower::{ForallToForLoop, ForallToParallelLoop, ParallelForToNestedFors};
pub use static_memory_planner::{ArenaMode, MemoryPlannerAlgorithm, StaticMemoryPlanner};
pub use inline::{Inline, InlineTable, OpRule};
pub use licm::LoopInvariantCodeMotion;
pub use lower_deallocations::LowerDeallocations;
pub use linalg_fold_elementwise::LinalgFoldIntoElementwise;
pub use affine_expand_index::AffineExpandIndexOps;
pub use affine_simplify_bounds::AffineSimplifyWithBounds;
pub use scf_parallel_tiling::ScfParallelLoopTiling;
pub use affine_licm::AffineLoopInvariantCodeMotion;
pub use affine_loop_normalize::AffineLoopNormalize;
pub use affine_loop_unroll::AffineLoopUnroll;
pub use control_flow_sink::ControlFlowSink;
pub use duplicate_function_elimination::DuplicateFunctionElimination;
pub use scf_for_peeling::ForLoopPeeling;
pub use shape_to_shape::ShapeToShapeLowering;
pub use set_llvm_data_layout::SetLlvmModuleDataLayout;
pub use scf_loop_specialization::{ForLoopRangeFolding, ForLoopSpecialization, ParallelLoopSpecialization};
pub use affine_fold_alias::AffineFoldMemRefAliasOps;
pub use fold_memref_alias::FoldMemRefAliasOps;
pub use math_expand::MathExpandOps;
pub use linalg_fold_unit_dims::LinalgFoldUnitExtentDims;
pub use promote_buffers::PromoteBuffersToStack;
pub use resolve_dims::ResolveShapedTypeResultDims;
pub use remove_dead_values::RemoveDeadValues;
pub use scf_for_canon::ScfForLoopCanonicalization;
pub use affine_vectorize::AffineVectorize;
pub use linalg_fuse::LinalgFuseElementwise;
pub use linalg_generalize::{GeneralizeTable, LinalgGeneralize};
pub use linalg_block_pack_matmul::{BlockPackOptions, LinalgBlockPackMatmul};
pub use scalarize_single_element_return::ScalarizeSingleElementTensorReturn;
pub use memref_expand::MemRefExpand;
pub use float_widening::{ArithEmulateUnsupportedFloats, MathExtendToSupportedTypes};
pub use math_fusion::{MathSincosFusion, MathUpliftToFma};
pub use simplify_depthwise_conv::SimplifyDepthwiseConv;
pub use linalg_to_loops::{LinalgToLoops, LoopKind};
pub use reify_result_shapes::ReifyResultShapes;
pub use elide_reinterpret_cast::ElideReinterpretCast;
pub use int_range_opts::{IntRangeNarrowing, IntRangeOptimizations, UnsignedWhenEquivalent};
pub use ownership_dealloc::{BufferDeallocationPipeline, OwnershipBasedBufferDeallocation};
pub use runtime_verification::GenerateRuntimeVerification;
pub use optimize_allocation_liveness::OptimizeAllocationLiveness;
pub(crate) use linalg_generalize::{NamedOps, upstream_named};
pub use linalg_inline_scalar::LinalgInlineScalarOperands;
pub use linalg_morph::{LinalgMorph, MorphDirections};
pub use one_shot_bufferize::{EliminateEmptyTensors, OneShotBufferize};
pub use sccp::Sccp;
pub use mem2reg::Mem2Reg;
pub use sroa::Sroa;
#[cfg(feature = "dialect-riscv")]
pub use riscv_pool::RiscvConstPool;
#[cfg(feature = "dialect-riscv")]
pub use riscv_regalloc::RiscvRegAlloc;
#[cfg(feature = "dialect-riscv")]
pub use riscv_sched::RiscvSched;
#[cfg(feature = "dialect-aarch64")]
pub use aarch64_ext_elim::Aarch64ExtElim;
#[cfg(feature = "dialect-aarch64")]
pub(crate) use aarch64_ext_elim::replaceable as ext_replaceable;
#[cfg(feature = "dialect-x86")]
pub use x86_ext_elim::X86ExtElim;
#[cfg(feature = "dialect-aarch64")]
pub use aarch64_post_ra::{Aarch64PostRa, Aarch64PostRaPeephole};
#[cfg(feature = "dialect-aarch64")]
pub use aarch64_sched::Aarch64Sched;
pub use simplify_regions::RegionSimplify;
pub use symbol_dce::SymbolDce;
pub use lower_vector_mask::LowerVectorMask;
pub use vector_multi_reduction::{LowerVectorMultiReduction, MultiReductionLowering};
pub use vector_shuffle_tree::LowerVectorToFromElementsToShuffleTree;
pub use lift_cf_to_scf::LiftControlFlowToScf;
