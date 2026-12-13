use super::*;

/// Get the World communicator, equivalent to `MPI_COMM_WORLD`
#[mlir::op(
    "mpi.comm_world",
    format = "attr-dict `:` type(results)"
)]
pub struct CommWorldOp {
    pub comm: Type<'static>,
}
