//! mlirpass: changing the IR. Pass management, pattern rewriting, analyses, and upstream MLIR's
//! transforms and lowerings that do not touch LLVM (SPEC phase 2), on mlircontext's `SSA<O>`
//! (SPEC phase 4).
//!
//! Everything here is generic over the op set `O`: what a pass needs of the ops it says in its
//! bounds (`O: Contains<T>`, an interface of mlirpass), so a pass that uses an op the set lacks
//! does not compile. No dynamic dispatch, no reflection: the one choice made by name at run time
//! is the pipeline (`--pass-pipeline`), a table of function pointers.
//!
//! The port is under way: the old sources wait in `src/legacy/` (not built) and leave it as they
//! are ported.

#![no_std]

extern crate alloc;
// `::mlirpass::` paths (what `interfaces!` writes) inside mlirpass itself
extern crate self as mlirpass;
#[cfg(feature = "std")]
extern crate std;

mod analysis;
mod conversion;
mod dialects;
mod interfaces;
mod pass;
mod region_branch;
mod rewrite;
mod symbols;
mod transforms;
#[cfg(feature = "all-dialects")]
mod upstream;

/// A dialect's ops of mlirpass's interfaces, at its `mod.rs`: `interfaces!(XDialect { I(OpA, ..) })`
pub use mlirpass_macros::interfaces;
pub use interfaces::{
    visit_promotable_aliaser_interface, visit_promotable_allocation_op_interface, visit_promotable_mem_op_interface, visit_promotable_op_interface, visit_promotable_region_op_interface, which_promotable_aliaser_interface,
    which_promotable_allocation_op_interface, which_promotable_mem_op_interface, which_promotable_op_interface, which_promotable_region_op_interface, PromotableAliaserInterface, PromotableAliaserInterfaceDialects, PromotableAliaserInterfaceOps,
    PromotableAliaserInterfaceRegistry, PromotableAliaserInterfaceVisitor, PromotableAllocationOpInterface, PromotableAllocationOpInterfaceDialects, PromotableAllocationOpInterfaceOps, PromotableAllocationOpInterfaceRegistry,
    PromotableAllocationOpInterfaceVisitor, PromotableMemOpInterface, PromotableMemOpInterfaceDialects, PromotableMemOpInterfaceOps, PromotableMemOpInterfaceRegistry, PromotableMemOpInterfaceVisitor, PromotableOpInterface,
    PromotableOpInterfaceDialects, PromotableOpInterfaceOps, PromotableOpInterfaceRegistry, PromotableOpInterfaceVisitor, PromotableRegionOpInterface, PromotableRegionOpInterfaceDialects, PromotableRegionOpInterfaceOps,
    PromotableRegionOpInterfaceRegistry, PromotableRegionOpInterfaceVisitor,
    visit_destructurable_allocation_op_interface, which_destructurable_allocation_op_interface, DestructurableAllocationOpInterface, DestructurableAllocationOpInterfaceDialects, DestructurableAllocationOpInterfaceOps, DestructurableAllocationOpInterfaceRegistry, DestructurableAllocationOpInterfaceVisitor,
    visit_safe_memory_slot_access_op_interface, which_safe_memory_slot_access_op_interface, SafeMemorySlotAccessOpInterface, SafeMemorySlotAccessOpInterfaceDialects, SafeMemorySlotAccessOpInterfaceOps, SafeMemorySlotAccessOpInterfaceRegistry, SafeMemorySlotAccessOpInterfaceVisitor,
    visit_destructurable_accessor_op_interface, which_destructurable_accessor_op_interface, DestructurableAccessorOpInterface, DestructurableAccessorOpInterfaceDialects, DestructurableAccessorOpInterfaceOps, DestructurableAccessorOpInterfaceRegistry, DestructurableAccessorOpInterfaceVisitor,
    visit_memory_space_cast_consumer_op_interface, which_memory_space_cast_consumer_op_interface, MemorySpaceCastConsumerOpInterface, MemorySpaceCastConsumerOpInterfaceDialects, MemorySpaceCastConsumerOpInterfaceOps, MemorySpaceCastConsumerOpInterfaceRegistry, MemorySpaceCastConsumerOpInterfaceVisitor,
    get_subelement_index_map, get_type_at_index,
};

pub use analysis::{memref_cast_foldable, Broadcast, DataLayout, MemrefLayout, MemrefReshape, effects, has_no_effect, is_memory_effect_free, is_speculatable, has_only_effect, has_ssa_dominance, is_trivially_dead, may_conflict, Dominance};
pub use region_branch::{InlineRegionBranchOp, MakeRegionBranchOpSuccessorInputsDead, RegionBranchCanonicalize, RemoveDeadRegionBranchOpSuccessorInputs, RemoveDuplicateSuccessorInputUses};
pub use pass::{check_unique, parse, BothPasses, Decl, NoVerify, Options, Pass, PassManager, PassSet, Verify};
#[cfg(feature = "dialect.spirv")]
pub use dialects::SpirvCanonicalizeGl;
#[cfg(feature = "dialect.spirv")]
pub use dialects::SpirvRewriteInserts;
#[cfg(feature = "dialect.spirv")]
pub use dialects::SpirvUnifyAliasedResource;
#[cfg(feature = "dialect.spirv")]
pub use dialects::MapMemrefSpirvStorageClass;
#[cfg(feature = "dialect.spirv")]
pub use dialects::SpirvWebgpuPrepare;
#[cfg(feature = "dialect.spirv")]
pub use dialects::SpirvLowerAbiAttrs;
#[cfg(all(feature = "dialect.spirv", feature = "dialect.cf"))]
pub use dialects::ConvertSpirvCfToCf;
#[cfg(feature = "dialect.spirv")]
pub use dialects::DecorateSpirvCompositeTypeLayout;
#[cfg(feature = "dialect.spirv")]
pub use dialects::SpirvPromoteToReplicatedConstants;
#[cfg(all(feature = "dialect.gpu", feature = "dialect.memref", feature = "dialect.affine"))]
pub use dialects::GpuDecomposeMemrefs;
#[cfg(all(feature = "dialect.bufferization", feature = "dialect.tensor"))]
pub use dialects::EmptyTensorToAllocTensor;
#[cfg(all(feature = "dialect.async", feature = "dialect.cf", feature = "dialect.func", feature = "dialect.arith", feature = "dialect.scf"))]
pub use dialects::AsyncToAsyncRuntime;
#[cfg(all(feature = "dialect.cf", feature = "dialect.scf", feature = "dialect.func", feature = "dialect.arith", feature = "dialect.ub"))]
pub use dialects::LiftCfToScf;
#[cfg(all(feature = "dialect.bufferization", feature = "dialect.func"))]
pub use dialects::DropEquivalentBufferResults;
#[cfg(all(feature = "dialect.bufferization", feature = "dialect.func", feature = "dialect.arith", feature = "dialect.scf"))]
pub use dialects::PromoteBuffersToStack;
#[cfg(all(feature = "dialect.bufferization", feature = "dialect.func", feature = "dialect.arith", feature = "dialect.scf"))]
pub use dialects::{BufferHoisting, BufferLoopHoisting};
#[cfg(all(feature = "dialect.bufferization", feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf"))]
pub use dialects::LowerDeallocations;
#[cfg(all(feature = "dialect.bufferization", feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf"))]
pub use dialects::OptimizeAllocationLiveness;
#[cfg(all(feature = "dialect.bufferization", feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.cf"))]
pub use dialects::BufferDeallocationPipeline;
#[cfg(all(feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf"))]
pub use dialects::ExpandRealloc;
#[cfg(all(feature = "dialect.memref", feature = "dialect.arith"))]
pub use dialects::{ExpandOps, MemRefReshapeOpConverter};
#[cfg(all(feature = "dialect.bufferization", feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf"))]
pub use dialects::BufferDeallocationSimplification;
#[cfg(all(feature = "dialect.bufferization", feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.cf"))]
pub use dialects::OwnershipBasedBufferDeallocation;
#[cfg(all(feature = "dialect.bufferization", feature = "dialect.func"))]
pub use dialects::BufferResultsToOutParams;
#[cfg(all(feature = "dialect.gpu", feature = "dialect.memref"))]
pub use dialects::GpuLaunchSinkIndexComputations;
#[cfg(all(feature = "dialect.gpu", feature = "dialect.arith"))]
pub use dialects::GpuKernelOutlining;
#[cfg(feature = "dialect.gpu")]
pub use dialects::{NvvmAttachTarget, SpirvAttachTarget, XevmAttachTarget};
#[cfg(all(feature = "dialect.gpu", feature = "dialect.memref", feature = "dialect.scf", feature = "dialect.vector"))]
pub use dialects::GpuEliminateBarriers;
#[cfg(all(feature = "dialect.math", feature = "dialect.func", feature = "dialect.arith", feature = "dialect.vector"))]
pub use conversion::ConvertMathToLibm;
#[cfg(all(feature = "dialect.index", feature = "dialect.spirv"))]
pub use conversion::ConvertIndexToSpirv;
#[cfg(all(feature = "dialect.ub", feature = "dialect.spirv"))]
pub use conversion::ConvertUbToSpirv;
#[cfg(all(feature = "dialect.cf", feature = "dialect.spirv"))]
pub use conversion::ConvertCfToSpirv;
#[cfg(all(feature = "dialect.func", feature = "dialect.spirv"))]
pub use conversion::ConvertFuncToSpirv;
#[cfg(all(feature = "dialect.scf", feature = "dialect.arith", feature = "dialect.index", feature = "dialect.func", feature = "dialect.memref", feature = "dialect.spirv"))]
pub use conversion::ConvertScfToSpirv;
#[cfg(all(feature = "dialect.arith", feature = "dialect.spirv"))]
pub use conversion::ConvertArithToSpirv;
#[cfg(all(feature = "dialect.memref", feature = "dialect.spirv"))]
pub use conversion::ConvertMemrefToSpirv;
#[cfg(all(feature = "dialect.math", feature = "dialect.spirv"))]
pub use conversion::ConvertMathToSpirv;
#[cfg(all(feature = "dialect.complex", feature = "dialect.spirv"))]
pub use conversion::ConvertComplexToSpirv;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.func", feature = "dialect.spirv"))]
pub use conversion::TosaToSpirvTosaMarkGraphConstants;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.func", feature = "dialect.spirv"))]
pub use conversion::TosaToSpirvTosa;
#[cfg(all(feature = "dialect.gpu", feature = "dialect.scf", feature = "dialect.arith", feature = "dialect.index", feature = "dialect.func", feature = "dialect.memref", feature = "dialect.vector", feature = "dialect.ub", feature = "dialect.spirv"))]
pub use conversion::ConvertGpuToSpirv;
#[cfg(all(feature = "dialect.vector", feature = "dialect.arith", feature = "dialect.memref", feature = "dialect.ub", feature = "dialect.spirv"))]
pub use conversion::ConvertVectorToSpirv;
#[cfg(all(feature = "dialect.tensor", feature = "dialect.arith", feature = "dialect.func", feature = "dialect.spirv"))]
pub use conversion::ConvertTensorToSpirv;
#[cfg(all(feature = "dialect.math", feature = "dialect.emitc"))]
pub use conversion::ConvertMathToEmitc;
#[cfg(all(feature = "dialect.arith", feature = "dialect.emitc"))]
pub use conversion::ConvertArithToEmitc;
#[cfg(all(feature = "dialect.func", feature = "dialect.emitc"))]
pub use conversion::ConvertFuncToEmitc;
#[cfg(all(feature = "dialect.scf", feature = "dialect.emitc"))]
pub use conversion::ConvertScfToEmitc;
#[cfg(all(feature = "dialect.memref", feature = "dialect.emitc"))]
pub use conversion::ConvertMemrefToEmitc;
#[cfg(all(feature = "dialect.emitc", feature = "dialect.arith", feature = "dialect.func", feature = "dialect.memref", feature = "dialect.scf"))]
pub use conversion::ConvertToEmitc;
#[cfg(all(feature = "dialect.wasmssa", feature = "dialect.func", feature = "dialect.arith", feature = "dialect.math", feature = "dialect.memref"))]
pub use conversion::RaiseWasmMlir;
#[cfg(all(feature = "dialect.bufferization", feature = "dialect.scf"))]
pub use conversion::ConvertBufferizationToMemref;
#[cfg(all(feature = "dialect.complex", feature = "dialect.func"))]
pub use conversion::ConvertComplexToLibm;
#[cfg(all(feature = "dialect.complex", feature = "dialect.arith", feature = "dialect.math"))]
pub use conversion::ConvertComplexToStandard;
#[cfg(all(feature = "dialect.arith", feature = "dialect.amdgpu", feature = "dialect.rocdl", feature = "dialect.llvm", feature = "dialect.vector"))]
pub use conversion::ConvertArithToAmdgpu;
#[cfg(all(feature = "dialect.scf", feature = "dialect.cf", feature = "dialect.arith"))]
pub use conversion::ConvertScfToCf;
#[cfg(all(feature = "dialect.math", feature = "dialect.func", feature = "dialect.arith", feature = "dialect.cf", feature = "dialect.scf", feature = "dialect.vector"))]
pub use conversion::ConvertMathToFuncs;
#[cfg(all(feature = "dialect.shape", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.tensor"))]
pub use conversion::ConvertShapeToStd;
#[cfg(all(feature = "dialect.shape", feature = "dialect.cf"))]
pub use conversion::ConvertShapeConstraints;
#[cfg(all(feature = "dialect.complex", feature = "dialect.func", feature = "dialect.arith"))]
pub use conversion::ConvertComplexToRocdlLibraryCalls;
#[cfg(all(feature = "dialect.acc", feature = "dialect.arith", feature = "dialect.scf"))]
pub use conversion::ConvertOpenAccToScf;
#[cfg(all(feature = "dialect.arm_neon", feature = "dialect.vector"))]
pub use conversion::ConvertArmNeon2dToIntr;
#[cfg(all(feature = "dialect.arm_sme", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.vector"))]
pub use conversion::ConvertArithToArmSme;
#[cfg(all(feature = "dialect.arm_sme", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.vector"))]
pub use conversion::ConvertArmSmeToScf;
#[cfg(all(feature = "dialect.linalg", feature = "dialect.memref", feature = "dialect.func"))]
pub use conversion::ConvertLinalgToStandard;
#[cfg(all(feature = "dialect.vector", feature = "dialect.x86", feature = "dialect.memref", feature = "dialect.tensor", feature = "dialect.arith", feature = "dialect.ub"))]
pub use conversion::ConvertVectorToAmx;
#[cfg(all(feature = "dialect.scf", feature = "dialect.omp", feature = "dialect.llvm", feature = "dialect.memref", feature = "dialect.arith"))]
pub use conversion::ConvertScfToOpenMp;
#[cfg(all(feature = "dialect.arm_sme", feature = "dialect.arm_sve", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.vector", feature = "dialect.memref"))]
pub use conversion::ConvertVectorToArmSme;
#[cfg(all(feature = "dialect.vector", feature = "dialect.scf", feature = "dialect.memref", feature = "dialect.tensor", feature = "dialect.arith", feature = "dialect.affine"))]
pub use conversion::ConvertVectorToScf;
#[cfg(all(feature = "dialect.vector", feature = "dialect.xegpu", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.gpu"))]
pub use conversion::ConvertVectorToXegpu;
#[cfg(all(feature = "dialect.vector", feature = "dialect.gpu", feature = "dialect.nvgpu", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.affine"))]
pub use conversion::ConvertVectorToGpu;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.ml_program"))]
pub use conversion::TosaToMlProgram;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.scf", feature = "dialect.tensor", feature = "dialect.arith"))]
pub use conversion::TosaToScf;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.arith"))]
pub use conversion::TosaToArith;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.tensor", feature = "dialect.arith"))]
pub use conversion::TosaToTensor;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.linalg", feature = "dialect.tensor", feature = "dialect.arith", feature = "dialect.math"))]
pub use conversion::TosaToLinalgNamed;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.linalg", feature = "dialect.tensor", feature = "dialect.arith", feature = "dialect.math", feature = "dialect.scf", feature = "dialect.index"))]
pub use conversion::TosaToLinalg;
#[cfg(feature = "all-dialects")]
pub use upstream::UpstreamPasses;
pub use transforms::{cse, equivalent, BubbleDownMemorySpaceCasts, Canonicalizer, ControlFlowSink, Cse, InlineRegistry, Inliner, LoopInvariantCodeMotion, Mem2Reg, Mem2RegRegistry, ReconcileUnrealizedCasts, Sroa, SroaRegistry, StripDebugInfo, SymbolDce, Transforms, TrivialDce};
pub use rewrite::{
    apply_greedily, constant_value, operand_constants, try_fold, walk_and_apply, BothPatterns, Canonicalize, Change, DialectList, DialectRewrites, Fold, FoldList, FoldResult, Folded, Folder, Folding, Folds, GreedyConfig, Materialize, NoConstants, NoFolding,
    NotConverged, Operands, Pattern, Patterns, Rewriter, Rewrites, Selection, apply_partial_conversion, apply_type_conversion, EveryOp, Except, InDialect, IsOp, TypeConversion, OpKind, OpSet, Target,
};
