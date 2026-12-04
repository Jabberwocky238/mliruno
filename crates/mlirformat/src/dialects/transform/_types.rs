#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// The transform ops of a custom form of MLIR's C++, and the function-like ops of other
// dialects that read as MLIR's function interface


// ---- from transform.gen.rs ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum FailurePropagationMode {
    #[doc(hidden)]
    #[serde(rename = "__0")]
    __0,
    #[serde(rename = "propagate")]
    Propagate,
    #[serde(rename = "suppress")]
    Suppress,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum MatchCmpIPredicate {
    #[serde(rename = "eq")]
    Eq,
    #[serde(rename = "ne")]
    Ne,
    #[serde(rename = "lt")]
    Lt,
    #[serde(rename = "le")]
    Le,
    #[serde(rename = "gt")]
    Gt,
    #[serde(rename = "ge")]
    Ge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum LayoutMapOption {
    #[serde(rename = "InferLayoutMap")]
    InferLayoutMap,
    #[serde(rename = "IdentityLayoutMap")]
    IdentityLayoutMap,
    #[serde(rename = "FullyDynamicLayoutMap")]
    FullyDynamicLayoutMap,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum MatchInterfaceEnum {
    #[serde(rename = "LinalgOp")]
    LinalgOp,
    #[serde(rename = "TilingInterface")]
    TilingInterface,
    #[serde(rename = "LoopLikeInterface")]
    LoopLikeInterface,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum TransposeMatmulInput {
    #[serde(rename = "lhs")]
    Lhs,
    #[serde(rename = "rhs")]
    Rhs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum WinogradConv2DFmr {
    #[serde(rename = "F_2_3")]
    F23,
    #[serde(rename = "F_4_3")]
    F43,
    #[serde(rename = "F_2_5")]
    F25,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum VectorContractLowering {
    #[serde(rename = "dot")]
    Dot,
    #[serde(rename = "llvmintr")]
    Llvmintr,
    #[serde(rename = "outerproduct")]
    Outerproduct,
    #[serde(rename = "parallelarith")]
    Parallelarith,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum VectorMultiReductionLowering {
    #[serde(rename = "innerparallel")]
    Innerparallel,
    #[serde(rename = "innerreduction")]
    Innerreduction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum VectorTransferSplit {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "vector-transfer")]
    VectorTransfer,
    #[serde(rename = "linalg-copy")]
    LinalgCopy,
    #[serde(rename = "force-in-bounds")]
    ForceInBounds,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum VectorTransposeLowering {
    #[serde(rename = "eltwise")]
    Eltwise,
    #[serde(rename = "llvmintr")]
    Llvmintr,
    #[serde(rename = "shuffle_1d")]
    Shuffle1d,
    #[serde(rename = "shuffle_16x16")]
    Shuffle16x16,
}
