#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `mpi.barrier`: Equivalent to `MPI_Barrier(comm)`
///
/// MPI_Barrier blocks execution until all processes in the communicator have
/// reached this routine.
///
/// This operation can optionally return an `!mpi.retval` value that can be used
/// to check for errors.
#[mlir::op("mpi.barrier", format = "`(` $comm `)` attr-dict (`->` type($retval)^)?", results(retval), effects(read(op), write(op)))]
pub struct Barrier<'a> {
    #[slot(comm_ty)]
    pub comm: ValueId,
    #[dtype(is = "!mpi.comm")]
    pub comm_ty: Type<'a>,
    #[dtype(is = "!mpi.retval")]
    pub retval: Vec<Type<'a>>,
}
