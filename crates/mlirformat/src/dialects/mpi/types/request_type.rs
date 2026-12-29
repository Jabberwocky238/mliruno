use crate::mlir;

/// `MPI_Request`
#[mlir::ty(
    "mpi.request",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RequestType;
