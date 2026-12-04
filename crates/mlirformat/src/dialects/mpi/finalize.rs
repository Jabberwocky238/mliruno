#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `mpi.finalize`: Finalize the MPI library, equivalent to `MPI_Finalize()`
///
/// This function cleans up the MPI state. Afterwards, no MPI methods may
/// be invoked (excpet for MPI_Get_version, MPI_Initialized, and MPI_Finalized).
/// Notably, MPI_Init cannot be called again in the same program.
///
/// This operation can optionally return an `!mpi.retval` value that can be used
/// to check for errors.
#[mlir::op("mpi.finalize", format = "attr-dict (`:` type($retval)^)?", results(retval), effects(read(op), write(op)))]
pub struct FinalizeOp<'a> {
    #[dtype(is = "!mpi.retval")]
    pub retval: Vec<Type<'a>>,
}
