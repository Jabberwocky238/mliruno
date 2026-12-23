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
#[cfg(feature = "dialect-riscv")]
mod riscv_xlen;
pub(crate) use conversions::LlvmTy;
pub(crate) use conversions::{case_values, case_values_wide, normalize};
pub(crate) use reify::Reifier;
#[cfg(feature = "dialect-riscv")]
pub(crate) use riscv_xlen::RvXlen;
pub(crate) use affine_apply::{ComposedApply, MapComposer, Ofr};
pub(crate) use memref_view::SubViewParts;
mod transforms;

pub use conversions::{AffineToScf, AmdgpuToRocdl, GpuRuntime, GpuToLlvm, GpuToNvvm, GpuToRocdl, MathToXevm, NvgpuToNvvm, NvvmToLlvm, XegpuToXevm, XevmToLlvm, ArithToAmdgpu, ArithToLlvm, CfToLlvm, ComplexRange, ComplexToLlvm, ComplexToStandard, TosaToLinalg, TosaToMLProgram, VectorToGpu, VectorToXeGPU, TosaToTensor, ConvertToLlvm, ExpandStridedMetadata, FuncToLlvm, IndexToLlvm, SelectAs, ArithExpand, ArithToApFloat, MathToApFloat, BufferizationToMemRef, ComplexToLibm, MathToEmitC, LanguageTarget, TensorToLinalg, ExpandOptions, ArithEmulateWideInt, ArithToEmitC, LinalgToStandard, ConvertToEmitC, FuncToEmitC, MemRefToEmitC, ElementwiseToLinalg, MathToFuncs, MathToLibm, MathToLlvm, MemRefToLlvm, UbToLlvm, LlvmTypes, ReconcileUnrealizedCasts, RequestCWrappers, ScfToCf, VectorToLlvm, VectorToLlvmOptions};
#[cfg(feature = "dialect-x86")]
pub use conversions::{LlvmToX86, VectorToAmx};
#[cfg(feature = "dialect-aarch64")]
pub use conversions::LlvmToAarch64;
#[cfg(feature = "dialect-riscv")]
pub use conversions::{ArithToRiscv, LlvmToRiscv};
pub use dialects::{ShardPartition, AddComdats, ArmSmeVectorLegalization, ArmSveLegalizeVectorStorage, ArmSmeOuterProductFusion, EnableArmStreaming, ArmStreamingMode, ArmZaMode, LowerQuantOps, SparseAssembler, SparseBufferRewrite, WrapFuncInClass, AsyncFuncToAsyncRuntime, AsyncParallelFor, AsyncToAsyncRuntime, ConvertAsyncToLlvm, AttachTarget, TargetKind, GpuMapParallelLoops, MappingPolicy, XeGPUBlocking, XeGPUPeepholeOptimizer, XeGPUVectorLinearize, XeGPUWgToSgDistribute, TosaArithConstantToTosaConst, TosaConvertIntegerTypeToSignless, TosaDowngrade1p1To1p0, TosaLayerwiseConstantFold, TosaOptionalDecompositions, AmdgpuEmulateAtomics, AmdgpuMaskedloadToLoad, AmdgpuResolveStridedMetadata, NvgpuOptimizeSharedMemory, Chipset, DiScopeForLlvmFunc, LegalizeForExport, UseDefaultVisibility, ConstraintElimination, ConstantCopyElim, DivByConstant, FloatConstantPool, PoolTarget, RematerializeConstants, StackColoring, SwitchToTable, GlobalValueNumbering, IndVarSimplify, InstCombine, LoopHoist, LoopRotate, RangeCheckSplit, LoopUnswitch, Reassociate, FunctionAttrs, JumpThreading, LoopUnroll, ScalarReplacementOfAggregates, TailCallElim};
#[cfg(feature = "dialect-aarch64")]
pub use dialects::Aarch64Peephole;
#[cfg(any(feature = "dialect-x86", feature = "dialect-aarch64"))]
pub use dialects::{LoopVectorize, SlpVectorize};
pub use manager::PassManager;
pub use transforms::{DeadSlotElim, PostRaForward, PreRegAlloc, RegAllocOnly, LowerVectorMask, LiftControlFlowToScf, LowerVectorToFromElementsToShuffleTree, LowerVectorMultiReduction, MultiReductionLowering, AffineFoldMemRefAliasOps, FoldMemRefAliasOps, MathExpandOps, AffineLoopInvariantCodeMotion, AffineLoopNormalize, AffineLoopUnroll, ControlFlowSink, DuplicateFunctionElimination, ForLoopPeeling, ShapeToShapeLowering, SetLlvmModuleDataLayout, ForLoopRangeFolding, ForLoopSpecialization, ParallelLoopSpecialization, AffineExpandIndexOps, AffineSimplifyWithBounds, ScfParallelLoopTiling, AffineVectorize, Canonicalize, GeneralizeTable, BlockPackOptions, LinalgBlockPackMatmul, ScalarizeSingleElementTensorReturn, MemRefExpand, OptimizeAllocationLiveness, ArithEmulateUnsupportedFloats, MathExtendToSupportedTypes, MathSincosFusion, MathUpliftToFma, SimplifyDepthwiseConv, LinalgToLoops, LoopKind, ReifyResultShapes, GenerateRuntimeVerification, BufferDeallocationPipeline, OwnershipBasedBufferDeallocation, ElideReinterpretCast, NormalizeMemRefs, FlattenMemRefs, FoldTensorSubsetOps, IntRangeNarrowing, IntRangeOptimizations, UnsignedWhenEquivalent, Inline, LinalgFoldIntoElementwise, LinalgFoldUnitExtentDims, PromoteBuffersToStack, RemoveDeadValues, ResolveShapedTypeResultDims, ScfForLoopCanonicalization, LinalgFuseElementwise, LinalgGeneralize, LinalgInlineScalarOperands, LinalgMorph, MorphDirections, OneShotBufferize, InlineTable, OpRule, LoopInvariantCodeMotion, Sccp, SymbolDce, CommonSubexpressionElimination, TrivialDeadCodeElimination, BufferHoisting, BufferLoopHoisting, BufferResultsToOutParams, DropEquivalentBufferResults, EliminateEmptyTensors, EmptyTensorToAllocTensor, ExpandRealloc, LowerDeallocations, BufferDeallocationSimplification, ForToWhileLoop, ForallToForLoop, ForallToParallelLoop, ParallelForToNestedFors, StaticMemoryPlanner, MemoryPlannerAlgorithm, ArenaMode, Mem2Reg, Sroa, RegionSimplify, Verifier, VerifyError};
#[cfg(feature = "dialect-x86")]
pub use transforms::{X86ExtElim, X86RegAlloc, X86Sched};
#[cfg(feature = "dialect-aarch64")]
pub use transforms::{Aarch64ExtElim, Aarch64PostRa, Aarch64PostRaPeephole, Aarch64RegAlloc, Aarch64Sched};
#[cfg(feature = "dialect-riscv")]
pub use transforms::{RiscvConstPool, RiscvRegAlloc, RiscvSched};
pub(crate) use transforms::{NamedOps, upstream_named};
