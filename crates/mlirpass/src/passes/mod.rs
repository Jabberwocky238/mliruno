//! 各个 pass 与管线：
//! - `manager.rs`：`PassManager`（按顺序跑一串 pass，嵌套管线按 op 并行）；
//! - `transforms/`：通用变换（对应 MLIR `mlir/lib/Transforms`）；
//! - `conversions/`：方言转换（对应 MLIR `mlir/lib/Conversion`），一个转换一个文件，如 `arith_to_llvm.rs`；
//! - `dialects/<方言>/`：方言专属的 pass。

mod affine_apply;
mod conversions;
mod dialects;
mod manager;
mod memref_view;
mod reify;
mod riscv_xlen;
pub(crate) use conversions::LlvmTy;
pub(crate) use conversions::{case_values, case_values_wide, normalize};
pub(crate) use reify::Reifier;
pub(crate) use riscv_xlen::RvXlen;
pub(crate) use affine_apply::{ComposedApply, MapComposer, Ofr};
pub(crate) use memref_view::SubViewParts;
mod transforms;

pub use conversions::{VectorToAmx, AffineToScf, AmdgpuToRocdl, GpuRuntime, GpuToLlvm, GpuToNvvm, GpuToRocdl, MathToXevm, NvgpuToNvvm, NvvmToLlvm, XegpuToXevm, XevmToLlvm, ArithToAmdgpu, ArithToLlvm, ArithToRiscv, CfToLlvm, ComplexRange, ComplexToLlvm, ComplexToStandard, TosaToLinalg, TosaToMLProgram, VectorToGpu, VectorToXeGPU, TosaToTensor, ConvertToLlvm, ExpandStridedMetadata, FuncToLlvm, IndexToLlvm, LlvmToAarch64, LlvmToRiscv, LlvmToX86, SelectAs, ArithExpand, ArithToApFloat, MathToApFloat, BufferizationToMemRef, ComplexToLibm, MathToEmitC, LanguageTarget, TensorToLinalg, ExpandOptions, ArithEmulateWideInt, ArithToEmitC, LinalgToStandard, ConvertToEmitC, FuncToEmitC, MemRefToEmitC, ElementwiseToLinalg, MathToFuncs, MathToLibm, MathToLlvm, MemRefToLlvm, UbToLlvm, LlvmTypes, ReconcileUnrealizedCasts, RequestCWrappers, ScfToCf, VectorToLlvm, VectorToLlvmOptions};
pub use dialects::{Aarch64Peephole, ShardPartition, AddComdats, ArmSmeVectorLegalization, ArmSveLegalizeVectorStorage, ArmSmeOuterProductFusion, EnableArmStreaming, ArmStreamingMode, ArmZaMode, LowerQuantOps, SparseAssembler, SparseBufferRewrite, WrapFuncInClass, AsyncFuncToAsyncRuntime, AsyncParallelFor, AsyncToAsyncRuntime, ConvertAsyncToLlvm, AttachTarget, TargetKind, GpuMapParallelLoops, MappingPolicy, XeGPUBlocking, XeGPUPeepholeOptimizer, XeGPUVectorLinearize, XeGPUWgToSgDistribute, TosaArithConstantToTosaConst, TosaConvertIntegerTypeToSignless, TosaDowngrade1p1To1p0, TosaLayerwiseConstantFold, TosaOptionalDecompositions, AmdgpuEmulateAtomics, AmdgpuMaskedloadToLoad, AmdgpuResolveStridedMetadata, NvgpuOptimizeSharedMemory, Chipset, DiScopeForLlvmFunc, LegalizeForExport, UseDefaultVisibility, ConstraintElimination, ConstantCopyElim, DivByConstant, FloatConstantPool, PoolTarget, RematerializeConstants, StackColoring, SwitchToTable, LoopVectorize, SlpVectorize, GlobalValueNumbering, IndVarSimplify, InstCombine, LoopHoist, LoopRotate, RangeCheckSplit, LoopUnswitch, Reassociate, FunctionAttrs, JumpThreading, LoopUnroll, ScalarReplacementOfAggregates, TailCallElim};
pub use manager::PassManager;
pub use transforms::{LowerVectorMask, LiftControlFlowToScf, LowerVectorToFromElementsToShuffleTree, LowerVectorMultiReduction, MultiReductionLowering, AffineFoldMemRefAliasOps, FoldMemRefAliasOps, MathExpandOps, AffineLoopInvariantCodeMotion, AffineLoopNormalize, AffineLoopUnroll, ControlFlowSink, DuplicateFunctionElimination, ForLoopPeeling, ShapeToShapeLowering, SetLlvmModuleDataLayout, ForLoopRangeFolding, ForLoopSpecialization, ParallelLoopSpecialization, AffineExpandIndexOps, AffineSimplifyWithBounds, ScfParallelLoopTiling, AffineVectorize, Canonicalize, GeneralizeTable, BlockPackOptions, LinalgBlockPackMatmul, ScalarizeSingleElementTensorReturn, MemRefExpand, OptimizeAllocationLiveness, ArithEmulateUnsupportedFloats, MathExtendToSupportedTypes, MathSincosFusion, MathUpliftToFma, SimplifyDepthwiseConv, LinalgToLoops, LoopKind, ReifyResultShapes, GenerateRuntimeVerification, BufferDeallocationPipeline, OwnershipBasedBufferDeallocation, ElideReinterpretCast, NormalizeMemRefs, FlattenMemRefs, FoldTensorSubsetOps, IntRangeNarrowing, IntRangeOptimizations, UnsignedWhenEquivalent, Inline, LinalgFoldIntoElementwise, LinalgFoldUnitExtentDims, PromoteBuffersToStack, RemoveDeadValues, ResolveShapedTypeResultDims, ScfForLoopCanonicalization, LinalgFuseElementwise, LinalgGeneralize, LinalgInlineScalarOperands, LinalgMorph, MorphDirections, OneShotBufferize, InlineTable, OpRule, LoopInvariantCodeMotion, Sccp, SymbolDce, CommonSubexpressionElimination, TrivialDeadCodeElimination, BufferHoisting, BufferLoopHoisting, BufferResultsToOutParams, DropEquivalentBufferResults, EliminateEmptyTensors, EmptyTensorToAllocTensor, ExpandRealloc, LowerDeallocations, BufferDeallocationSimplification, ForToWhileLoop, ForallToForLoop, ForallToParallelLoop, ParallelForToNestedFors, StaticMemoryPlanner, MemoryPlannerAlgorithm, ArenaMode, Mem2Reg, Sroa, RegionSimplify, Aarch64RegAlloc, RiscvRegAlloc, RiscvSched, Aarch64Sched, Aarch64ExtElim, X86ExtElim, Aarch64PostRa, X86RegAlloc, X86Sched, Verifier, VerifyError};
pub(crate) use transforms::{NamedOps, upstream_named};
