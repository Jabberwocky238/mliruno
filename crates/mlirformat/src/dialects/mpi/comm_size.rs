#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `mpi.comm_size`: Get the size of the group associated to the communicator, equivalent to `MPI_Comm_size(comm, &size)`
///
/// This operation can optionally return an `!mpi.retval` value that can be used
/// to check for errors.
#[mlir::op("mpi.comm_size", format = "`(` $comm `)` attr-dict `:` type($retval, $size)", results(retval, size), effects())]
pub struct CommSizeOp<'a> {
    #[slot(comm_ty)]
    pub comm: ValueId,
    #[dtype(is = "!mpi.comm")]
    pub comm_ty: Type<'a>,
    #[dtype(is = "!mpi.retval")]
    pub retval: Vec<Type<'a>>,
    #[dtype(is = i32)]
    pub size: Type<'a>,
}
