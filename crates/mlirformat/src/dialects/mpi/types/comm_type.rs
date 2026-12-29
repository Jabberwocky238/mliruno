use crate::mlir;

/// `MPI_Comm`
#[mlir::ty("mpi.comm")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CommType;
