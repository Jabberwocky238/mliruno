use crate::mlir;

/// 返回码
#[mlir::ty(
    "mpi.retval",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RetvalType;
