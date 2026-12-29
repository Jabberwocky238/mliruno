//! shard 方言的枚举属性；取值的名字、数值与次序同上游 ODS。

use crate::mlir;

/// 上游 `ReductionKind`：`#shard<partial sum>`
#[mlir::attr(
    "shard.partial",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum ReductionKind {
    sum = 1,
    max,
    min,
    product,
    average,
    bitwise_and,
    bitwise_or,
    bitwise_xor,
    generic = 100,
}
