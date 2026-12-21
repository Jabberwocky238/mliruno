//! mliruno IR 变换：Pass / PassManager，按 op 嵌套原生并行（SPEC 第 7 节）。
//!
//! - [`Pass`]：每个 pass 是一个结构体，在一个 op 上运行；`PassManager` 自身也是 `Pass`，可以嵌套。
//! - 并行：[`PassManager::nest`] 让内层管线跑在某类子 op 上；这些子 op 各自借出（`SsaCfg::lend`）成独立的 IR，
//!   交给执行器并行处理，完成后归还（`unlend`），id 不变。被嵌套的 op 必须与外界隔离（没有 operand / result /
//!   successor，内部不引用外部的值），同 MLIR 的 `IsolatedFromAbove`。
//! - 执行器：入口传任意 `functable::Executor`（moremath 的 `ThreadSingle` / `ThreadMulti`），库内经 `mlirformat::Exec` 以 dyn 形式传递。

extern crate alloc;

mod alias;
mod behaviors;
mod consts;
mod error;
mod pass;
mod passes;

pub use behaviors::{Access, Alias, AliasingOperand, Allocation, Behaviors, BufferAnalysis, Branch, Bufferize, BufferizeError, BufferizeOptions, BufferizeTable, Bufferizer, FuncState, Heuristic, LayoutMap, MemorySpace, OneShotState, Relation, Slice, SliceDim, Traversal, BranchCx, BranchTable, Fold, FoldOutcome, FoldTable, Folded, Materialize, Point, PromotableRegion, PromoteTable, RegionBranch, RegionBranchTable, RegionTerminator, Rewriter, Rule, RuleTable, SlotAccess, Successor};
pub(crate) use behaviors::Change;
pub use error::PassError;
pub use pass::{Pass, PassCx};
pub use alias::{P32, P64, PtrWidth};
pub use behaviors::{Lanes, Reduction, Widen, WidenTable};
pub use behaviors::{IteratorType, Partition, PartitionTable, Partitioner, Shared, Sharding, trivially_shardable};
pub use behaviors::{Combine, CombineTable, Combiner, SpecCx, Speculatability, Speculate, SpeculateTable, CmpPred, ConstantIntRanges, InferIntRange, IntRangeTable, IntRanges, ReduceKind, VecOp};
pub use passes::{AddComdats, ShardPartition, LowerVectorMask, ArmSmeVectorLegalization, VectorToAmx, ArmSveLegalizeVectorStorage, ArmSmeOuterProductFusion, EnableArmStreaming, ArmStreamingMode, ArmZaMode, AmdgpuToRocdl, GpuRuntime, GpuToLlvm, GpuToNvvm, GpuToRocdl, MathToXevm, NvgpuToNvvm, NvvmToLlvm, XegpuToXevm, XevmToLlvm, ArithToAmdgpu, AmdgpuEmulateAtomics, AmdgpuMaskedloadToLoad, AmdgpuResolveStridedMetadata, NvgpuOptimizeSharedMemory, Chipset, AffineToScf, ArithToLlvm, ArithToRiscv, CfToLlvm, ComplexRange, ComplexToLlvm, ComplexToStandard, TosaToLinalg, TosaToMLProgram, VectorToGpu, VectorToXeGPU, AttachTarget, TargetKind, GpuMapParallelLoops, MappingPolicy, XeGPUBlocking, XeGPUPeepholeOptimizer, XeGPUVectorLinearize, XeGPUWgToSgDistribute, TosaToTensor, TosaArithConstantToTosaConst, TosaConvertIntegerTypeToSignless, TosaDowngrade1p1To1p0, TosaLayerwiseConstantFold, TosaOptionalDecompositions, ConvertToLlvm, ExpandStridedMetadata, FuncToLlvm, IndexToLlvm, LlvmToAarch64, LlvmToRiscv, LlvmToX86, SelectAs, ArithExpand, ArithToApFloat, MathToApFloat, BufferizationToMemRef, ComplexToLibm, MathToEmitC, LanguageTarget, TensorToLinalg, ExpandOptions, ArithToEmitC, LinalgToStandard, ConvertToEmitC, FuncToEmitC, MemRefToEmitC, LowerQuantOps, SparseAssembler, SparseBufferRewrite, LiftControlFlowToScf, LowerVectorToFromElementsToShuffleTree, LowerVectorMultiReduction, MultiReductionLowering, WrapFuncInClass, AsyncFuncToAsyncRuntime, AsyncParallelFor, AsyncToAsyncRuntime, ConvertAsyncToLlvm, ElementwiseToLinalg, MathToFuncs, MathToLibm, MathToLlvm, MemRefToLlvm, UbToLlvm, LlvmTypes, ReconcileUnrealizedCasts, RequestCWrappers, ScfToCf, VectorToLlvm, VectorToLlvmOptions, AffineFoldMemRefAliasOps, FoldMemRefAliasOps, MathExpandOps, AffineLoopInvariantCodeMotion, AffineLoopNormalize, AffineLoopUnroll, ControlFlowSink, DuplicateFunctionElimination, ForLoopPeeling, ShapeToShapeLowering, SetLlvmModuleDataLayout, ForLoopRangeFolding, ForLoopSpecialization, ParallelLoopSpecialization, AffineExpandIndexOps, AffineSimplifyWithBounds, ScfParallelLoopTiling, AffineVectorize, Canonicalize, CommonSubexpressionElimination, TrivialDeadCodeElimination, BufferHoisting, BufferLoopHoisting, BufferResultsToOutParams, DropEquivalentBufferResults, EliminateEmptyTensors, EmptyTensorToAllocTensor, ExpandRealloc, LowerDeallocations, BufferDeallocationSimplification, ForToWhileLoop, ForallToForLoop, ForallToParallelLoop, ParallelForToNestedFors, StaticMemoryPlanner, MemoryPlannerAlgorithm, ArenaMode, GeneralizeTable, BlockPackOptions, LinalgBlockPackMatmul, ScalarizeSingleElementTensorReturn, MemRefExpand, OptimizeAllocationLiveness, ArithEmulateUnsupportedFloats, MathExtendToSupportedTypes, MathSincosFusion, MathUpliftToFma, SimplifyDepthwiseConv, LinalgToLoops, LoopKind, ReifyResultShapes, GenerateRuntimeVerification, BufferDeallocationPipeline, OwnershipBasedBufferDeallocation, ElideReinterpretCast, NormalizeMemRefs, FlattenMemRefs, FoldTensorSubsetOps, IntRangeNarrowing, IntRangeOptimizations, UnsignedWhenEquivalent, ArithEmulateWideInt, Inline, InlineTable, LinalgFoldIntoElementwise, LinalgFoldUnitExtentDims, PromoteBuffersToStack, RemoveDeadValues, ResolveShapedTypeResultDims, ScfForLoopCanonicalization, LinalgFuseElementwise, LinalgGeneralize, LinalgInlineScalarOperands, LinalgMorph, MorphDirections, OneShotBufferize, OpRule, LoopInvariantCodeMotion, LoopHoist, LoopRotate, RangeCheckSplit, LoopUnswitch, Reassociate, FunctionAttrs, JumpThreading, LoopUnroll, DiScopeForLlvmFunc, LegalizeForExport, UseDefaultVisibility, ConstraintElimination, ConstantCopyElim, DivByConstant, FloatConstantPool, PoolTarget, RematerializeConstants, StackColoring, SwitchToTable, LoopVectorize, SlpVectorize, GlobalValueNumbering, IndVarSimplify, InstCombine, Mem2Reg, Sroa, ScalarReplacementOfAggregates, Aarch64RegAlloc, RiscvRegAlloc, RiscvSched, Aarch64Sched, Aarch64ExtElim, Aarch64Peephole, X86ExtElim, Aarch64PostRa, X86RegAlloc, X86Sched, PassManager, Sccp, RegionSimplify, SymbolDce, TailCallElim, Verifier, VerifyError};

/// 编译期断言：嵌套并行要把借出的 `SsaCfg` 交给别的线程（Send），并在各线程共享 `Context` / `Dialects`（Sync）
const _: () = {
    const fn send<T: Send>() {}
    const fn sync<T: Sync>() {}
    send::<mlirformat::SsaCfg<'static>>();
    sync::<mlircontext::Context>();
    sync::<mlirformat::Dialects>();
};

/// 测试统一用多线程执行器，线程数取全局默认（工作区 .cargo/config.toml 的 MOREMATH_THREADS）
#[cfg(test)]
fn test_exec() -> moremath::ThreadMulti {
    moremath::ThreadMulti::default()
}
