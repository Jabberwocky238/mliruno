use alloc::string::String;
use alloc::vec::Vec;

use crate::mlir;

/// 目标特性
#[mlir::attr(
    "llvm.target_features",
    format = "`<` `[` ($features^)? `]` `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct TargetFeatures {
    /// `+sse`、`-avx` ..
    pub features: Vec<String>,
}
