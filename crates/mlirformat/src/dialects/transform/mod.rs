//! transform 方言：用 IR 描述对 IR 的变换（MLIR 的 Transform dialect），含各方言的变换扩展。
//! 注册哪些 op 由使用者负责：`TransformDialect::default()` 后逐个 `register_op`。
//!
//! op 按出处分在子模块里（`base` 是 transform 本身，`structured` 是 linalg 的变换，其余以方言命名），
//! 全部从这里导出。MLIR 里用 `custom<..>` 的 op 手写读写。

#[allow(unused_imports)]
use mlircontext::{Attribute, Context, IntoStatic, Op, RegionId, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::dialect("transform")]
pub struct TransformDialect;

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum LayoutMapOption {
    InferLayoutMap = 0,
    IdentityLayoutMap = 1,
    FullyDynamicLayoutMap = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum FailurePropagationMode {
    #[case = "propagate"]
    Propagate = 1,
    #[case = "suppress"]
    Suppress = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum MatchInterfaceEnum {
    LinalgOp = 0,
    TilingInterface = 1,
    LoopLikeInterface = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum TransposeMatmulInput {
    lhs = 0,
    rhs = 1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum WinogradConv2DFmr {
    F_2_3 = 0,
    F_4_3 = 1,
    F_2_5 = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum MatchCmpIPredicate {
    eq = 0,
    ne = 1,
    lt = 2,
    le = 3,
    gt = 4,
    ge = 5,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum VectorContractLowering {
    #[case = "dot"]
    Dot = 0,
    #[case = "llvmintr"]
    LLVMIntr = 1,
    #[case = "outerproduct"]
    OuterProduct = 2,
    #[case = "parallelarith"]
    ParallelArith = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum VectorTransposeLowering {
    #[case = "eltwise"]
    EltWise = 0,
    #[case = "llvmintr"]
    LLVMIntr = 1,
    #[case = "shuffle_1d"]
    Shuffle1D = 2,
    #[case = "shuffle_16x16"]
    Shuffle16x16 = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum VectorMultiReductionLowering {
    #[case = "innerparallel"]
    InnerParallel = 0,
    #[case = "innerreduction"]
    InnerReduction = 1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum VectorTransferSplit {
    #[case = "none"]
    None = 0,
    #[case = "vector-transfer"]
    VectorTransfer = 1,
    #[case = "linalg-copy"]
    LinalgCopy = 2,
    #[case = "force-in-bounds"]
    ForceInBounds = 3,
}

mod syntax;
mod affine;
mod arm_neon;
mod arm_sve;
mod base;
mod bufferization;
mod dlti;
mod func;
mod gpu;
mod memref;
mod nvgpu;
mod scf;
mod sparse_tensor;
mod structured;
mod tensor;
mod vector;
mod x86;
mod xegpu;

pub use affine::*;
pub use arm_neon::*;
pub use arm_sve::*;
pub use base::*;
pub use bufferization::*;
pub use dlti::*;
pub use func::*;
pub use gpu::*;
pub use memref::*;
pub use nvgpu::*;
pub use scf::*;
pub use sparse_tensor::*;
pub use structured::*;
pub use tensor::*;
pub use vector::*;
pub use x86::*;
pub use xegpu::*;
