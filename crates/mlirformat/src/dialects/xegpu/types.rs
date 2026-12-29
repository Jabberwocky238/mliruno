//! xegpu 方言没有参数的类型。

use crate::mlir;

/// 命名屏障
#[mlir::ty("xegpu.nbarrier")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NbarrierType;
