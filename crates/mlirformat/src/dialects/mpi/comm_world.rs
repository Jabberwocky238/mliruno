#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `mpi.comm_world`: Get the World communicator, equivalent to `MPI_COMM_WORLD`
///
/// This operation returns the predefined MPI_COMM_WORLD communicator.
#[mlir::op("mpi.comm_world", format = "attr-dict `:` qualified(type($comm))", results(comm), effects())]
pub struct CommWorldOp<'a> {
    #[dtype(is = "!mpi.comm")]
    pub comm: Type<'a>,
}
