//! 方言专属的 pass（SPEC 7.2：`passes/dialects/<方言>/`）

mod amdgpu;
mod gpu;
mod llvm;
mod tosa;

pub use tosa::{TosaArithConstantToTosaConst, TosaConvertIntegerTypeToSignless, TosaDowngrade1p1To1p0, TosaLayerwiseConstantFold, TosaOptionalDecompositions};
pub use gpu::{AttachTarget, TargetKind};
pub use amdgpu::{AmdgpuEmulateAtomics, AmdgpuMaskedloadToLoad, Chipset};

pub use llvm::{DiScopeForLlvmFunc, GlobalValueNumbering, IndVarSimplify, InstCombine, LoopHoist, LoopRotate, LoopUnroll, ScalarReplacementOfAggregates, TailCallElim};
