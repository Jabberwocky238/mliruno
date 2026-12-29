//! mpi 方言的类型；参数、写法同上游 ODS。

use crate::mlir;

/// `MPI_Comm`
#[mlir::ty("mpi.comm")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CommType;

/// `MPI_Request`
#[mlir::ty("mpi.request")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RequestType;

/// 返回码
#[mlir::ty("mpi.retval")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RetvalType;

/// `MPI_Status`
#[mlir::ty("mpi.status")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StatusType;
