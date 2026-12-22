//! 方言专属的 pass（SPEC 7.2：`passes/dialects/<方言>/`）

#[cfg(feature = "dialect-aarch64")]
mod aarch64;
mod amdgpu;
mod async_;
mod nvgpu;
mod arm;
mod emitc;
mod quant;
mod sparse_tensor;
mod gpu;
mod llvm;
mod shard;
mod tosa;
mod xegpu;

#[cfg(feature = "dialect-aarch64")]
pub use aarch64::Aarch64Peephole;
pub use shard::ShardPartition;
pub use tosa::{TosaArithConstantToTosaConst, TosaConvertIntegerTypeToSignless, TosaDowngrade1p1To1p0, TosaLayerwiseConstantFold, TosaOptionalDecompositions};
pub use gpu::{AttachTarget, GpuMapParallelLoops, MappingPolicy, TargetKind};
pub use xegpu::{XeGPUBlocking, XeGPUPeepholeOptimizer, XeGPUVectorLinearize, XeGPUWgToSgDistribute};
pub(crate) use xegpu::{block_io as xegpu_block_io, chip as xegpu_chip};
pub use emitc::WrapFuncInClass;
pub use async_::{AsyncFuncToAsyncRuntime, AsyncParallelFor, AsyncToAsyncRuntime, ConvertAsyncToLlvm};
pub use quant::LowerQuantOps;
pub use sparse_tensor::{SparseAssembler, SparseBufferRewrite};
pub use arm::{ArmSmeVectorLegalization, ArmSveLegalizeVectorStorage, ArmSmeOuterProductFusion, EnableArmStreaming, ArmStreamingMode, ArmZaMode};
pub use nvgpu::NvgpuOptimizeSharedMemory;
pub use amdgpu::{AmdgpuEmulateAtomics, AmdgpuMaskedloadToLoad, AmdgpuResolveStridedMetadata, Chipset};

pub(crate) use llvm::{Cfg, loops};
pub use llvm::{AddComdats, ConstantCopyElim, ConstraintElimination, DivByConstant, FloatConstantPool, PoolTarget, RematerializeConstants, StackColoring, SwitchToTable, DiScopeForLlvmFunc, LegalizeForExport, UseDefaultVisibility, GlobalValueNumbering, IndVarSimplify, InstCombine, LoopHoist, LoopRotate, RangeCheckSplit, LoopUnswitch, Reassociate, FunctionAttrs, JumpThreading, LoopUnroll, ScalarReplacementOfAggregates, TailCallElim};
#[cfg(any(feature = "dialect-x86", feature = "dialect-aarch64"))]
pub use llvm::{LoopVectorize, SlpVectorize};
