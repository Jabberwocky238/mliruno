use crate::mlir;

/// `MPI_Status`
#[mlir::ty("mpi.status")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StatusType;
