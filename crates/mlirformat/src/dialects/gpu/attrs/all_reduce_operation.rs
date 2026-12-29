use crate::mlir;

/// 归约的运算
#[mlir::attr(
    "gpu.all_reduce_op",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum AllReduceOperation {
    add,
    mul,
    minui,
    minsi,
    minnumf,
    maxui,
    maxsi,
    maxnumf,
    and,
    or,
    xor,
    minimumf,
    maximumf,
}
