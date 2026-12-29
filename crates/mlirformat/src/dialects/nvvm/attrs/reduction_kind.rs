use crate::mlir;

/// 上游 `ReductionKind`：`#nvvm<reduction_kind add>`
#[mlir::attr(
    "nvvm.reduction_kind",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum ReductionKind {
    add = 1,
    and,
    max,
    min,
    or,
    umax,
    umin,
    xor,
    fmin,
    fmax,
}
