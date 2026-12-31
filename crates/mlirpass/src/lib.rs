//! mliruno IR 变换：Pass / PassManager，按 op 嵌套原生并行（SPEC 第 7 节）。
//!
//! - [`Pass`]：每个 pass 是一个结构体，在一个 op 上运行；`PassManager` 自身也是 `Pass`，可以嵌套。
//! - 并行：[`PassManager::nest`] 让内层管线跑在某类子 op 上；这些子 op 各自借出（`StaticSingleAssignment::lend`）成独立的 IR，
//!   交给执行器并行处理，完成后归还（`unlend`），id 不变。被嵌套的 op 必须与外界隔离（没有 operand / result /
//!   successor，内部不引用外部的值），同 MLIR 的 `IsolatedFromAbove`。
//! - 执行器：入口建一个 `functable::MultiThreadExecutor`（只要一个线程就 `from(NonZeroUsize::MIN)`），一路传下去；库内不自己建。

// 选指令、寄存器分配、调度的公共部分按三个架构的需要写，少编几个架构时有些就没人用；三个都开时照常检查
#![cfg_attr(not(all(feature = "dialect-x86", feature = "dialect-aarch64", feature = "dialect-riscv")), allow(dead_code, unused_imports, unused_mut, unused_variables))]

extern crate alloc;

mod analysis;
mod behaviors;
mod consts;
mod error;
mod pass;
mod passes;
mod ptr_width;
mod rewriter;

use mlircontext::StaticSingleAssignment;
pub use behaviors::{Access, Alias, AliasingOperand, Allocation, Behaviors, BufferAnalysis, Branch, Bufferize, BufferizeError, BufferizeOptions, Bufferizer, Bufferizes, FuncState, Heuristic, LayoutMap, MemorySpace, OneShotState, Relation, Slice, SliceDim, Traversal, BranchCx, Branches, Fold, FoldOutcome, Folded, Folds, Generalizes, Materialize, OpRow, Point, PromotableRegion, Promotes, RegionBranch, RegionBranches, RegionTerminator, RuleRewriter, Rule, RuleTable, SlotAccess, Successor};
pub use rewriter::Rewriter;
pub(crate) use rewriter::Change;
pub use error::PassError;
pub use pass::Pass;
pub use analysis::{IntRangeOptions, IntRanges, PassRewriter, Shared};
pub use ptr_width::{P32, P64, PtrWidth};
pub use behaviors::{Lanes, Reduction, Widen, Widens};
pub use behaviors::{IteratorType, Partition, Partitioner, Partitions, SharedPartition, Sharding, trivially_shardable};
pub use behaviors::{Combine, Combiner, Combines, SpecCx, Speculatability, Speculate, Speculates, CmpPred, ConstantIntRanges, InferIntRange, InferRanges, ReduceKind, VecOp};
pub use passes::{DeadSlotElim, PostRaForward, PreRegAlloc, RegAllocOnly, AddComdats, ShardPartition, LowerVectorMask, ArmSmeVectorLegalization, ArmSveLegalizeVectorStorage, ArmSmeOuterProductFusion, EnableArmStreaming, ArmStreamingMode, ArmZaMode, AmdgpuToRocdl, GpuRuntime, GpuToLlvm, GpuToNvvm, GpuToRocdl, MathToXevm, NvgpuToNvvm, NvvmToLlvm, XegpuToXevm, XevmToLlvm, ArithToAmdgpu, AmdgpuEmulateAtomics, AmdgpuMaskedloadToLoad, AmdgpuResolveStridedMetadata, NvgpuOptimizeSharedMemory, Chipset, AffineToScf, ArithToLlvm, CfToLlvm, ComplexRange, ComplexToLlvm, ComplexToStandard, TosaToLinalg, TosaToMLProgram, VectorToGpu, VectorToXeGPU, AttachTarget, TargetKind, GpuMapParallelLoops, MappingPolicy, XeGPUBlocking, XeGPUPeepholeOptimizer, XeGPUVectorLinearize, XeGPUWgToSgDistribute, TosaToTensor, TosaArithConstantToTosaConst, TosaConvertIntegerTypeToSignless, TosaDowngrade1p1To1p0, TosaLayerwiseConstantFold, TosaOptionalDecompositions, ConvertToLlvm, ExpandStridedMetadata, FuncToLlvm, IndexToLlvm, SelectAs, ArithExpand, ArithToApFloat, MathToApFloat, BufferizationToMemRef, ComplexToLibm, MathToEmitC, LanguageTarget, TensorToLinalg, ExpandOptions, ArithToEmitC, LinalgToStandard, ConvertToEmitC, FuncToEmitC, MemRefToEmitC, LowerQuantOps, SparseAssembler, SparseBufferRewrite, LiftControlFlowToScf, LowerVectorToFromElementsToShuffleTree, LowerVectorMultiReduction, MultiReductionLowering, WrapFuncInClass, AsyncFuncToAsyncRuntime, AsyncParallelFor, AsyncToAsyncRuntime, ConvertAsyncToLlvm, ElementwiseToLinalg, MathToFuncs, MathToLibm, MathToLlvm, MemRefToLlvm, UbToLlvm, LlvmTypes, ReconcileUnrealizedCasts, RequestCWrappers, ScfToCf, VectorToLlvm, VectorToLlvmOptions, AffineFoldMemRefAliasOps, FoldMemRefAliasOps, MathExpandOps, AffineLoopInvariantCodeMotion, AffineLoopNormalize, AffineLoopUnroll, ControlFlowSink, DuplicateFunctionElimination, ForLoopPeeling, ShapeToShapeLowering, SetLlvmModuleDataLayout, ForLoopRangeFolding, ForLoopSpecialization, ParallelLoopSpecialization, AffineExpandIndexOps, AffineSimplifyWithBounds, ScfParallelLoopTiling, AffineVectorize, Canonicalize, CommonSubexpressionElimination, TrivialDeadCodeElimination, BufferHoisting, BufferLoopHoisting, BufferResultsToOutParams, DropEquivalentBufferResults, EliminateEmptyTensors, EmptyTensorToAllocTensor, ExpandRealloc, LowerDeallocations, BufferDeallocationSimplification, ForToWhileLoop, ForallToForLoop, ForallToParallelLoop, ParallelForToNestedFors, StaticMemoryPlanner, MemoryPlannerAlgorithm, ArenaMode, BlockPackOptions, LinalgBlockPackMatmul, ScalarizeSingleElementTensorReturn, MemRefExpand, OptimizeAllocationLiveness, ArithEmulateUnsupportedFloats, MathExtendToSupportedTypes, MathSincosFusion, MathUpliftToFma, SimplifyDepthwiseConv, LinalgToLoops, LoopKind, ReifyResultShapes, GenerateRuntimeVerification, BufferDeallocationPipeline, OwnershipBasedBufferDeallocation, ElideReinterpretCast, NormalizeMemRefs, FlattenMemRefs, FoldTensorSubsetOps, IntRangeNarrowing, IntRangeOptimizations, UnsignedWhenEquivalent, ArithEmulateWideInt, Inline, InlineTable, LinalgFoldIntoElementwise, LinalgFoldUnitExtentDims, PromoteBuffersToStack, RemoveDeadValues, ResolveShapedTypeResultDims, ScfForLoopCanonicalization, LinalgFuseElementwise, LinalgGeneralize, LinalgInlineScalarOperands, LinalgMorph, MorphDirections, OneShotBufferize, OpRule, LoopInvariantCodeMotion, LoopHoist, LoopRotate, RangeCheckSplit, LoopUnswitch, Reassociate, FunctionAttrs, JumpThreading, LoopUnroll, DiScopeForLlvmFunc, LegalizeForExport, UseDefaultVisibility, ConstraintElimination, ConstantCopyElim, DivByConstant, FloatConstantPool, PoolTarget, RematerializeConstants, StackColoring, SwitchToTable, GlobalValueNumbering, IndVarSimplify, InstCombine, Mem2Reg, Sroa, ScalarReplacementOfAggregates, PassManager, Sccp, RegionSimplify, SymbolDce, TailCallElim, Verifier, VerifyError};
// 各架构的选指令、调度、寄存器分配等：开了对应的 `dialect-*` 特性才有
#[cfg(feature = "dialect-x86")]
pub use passes::{LlvmToX86, VectorToAmx, X86ExtElim, X86RegAlloc, X86Sched};
#[cfg(feature = "dialect-aarch64")]
pub use passes::{Aarch64ExtElim, Aarch64Peephole, Aarch64PostRa, Aarch64PostRaPeephole, Aarch64RegAlloc, Aarch64Sched, LlvmToAarch64};
#[cfg(feature = "dialect-riscv")]
pub use passes::{ArithToRiscv, LlvmToRiscv, RiscvConstPool, RiscvRegAlloc, RiscvSched};
// 向量化按目标的合法宽度做，目前只有 aarch64 / x86
#[cfg(any(feature = "dialect-x86", feature = "dialect-aarch64"))]
pub use passes::{LoopVectorize, SlpVectorize};

/// 编译期断言：嵌套并行要把借出的 `StaticSingleAssignment` 交给别的线程（Send），并在各线程共享 `Context` / `Dialects` / `Behaviors`（Sync）
const _: () = {
    const fn send<T: Send>() {}
    const fn sync<T: Sync>() {}
    send::<StaticSingleAssignment<'_>>();
    sync::<mlircontext::Context>();
    sync::<mlirformat::Dialects>();
    sync::<Behaviors>();
};

/// 测试统一用多线程执行器，线程数取全局默认（工作区 .cargo/config.toml 的 FUNCTABLE_THREADS）
#[cfg(test)]
fn test_exec() -> functable::MultiThreadExecutor {
    functable::MultiThreadExecutor::default()
}

/// 只用调用线程的执行器
#[cfg(test)]
fn one_thread() -> functable::MultiThreadExecutor {
    functable::MultiThreadExecutor::from(core::num::NonZeroUsize::MIN)
}
