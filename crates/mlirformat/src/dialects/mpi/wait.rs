#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `mpi.wait`: Equivalent to `MPI_Wait(req, MPI_STATUS_IGNORE)`
///
/// MPI_Wait blocks execution until the request has completed.
///
/// The MPI_Status is set to `MPI_STATUS_IGNORE`, as the status object
/// is not yet ported to MLIR.
///
/// This operation can optionally return an `!mpi.retval` value that can be used
/// to check for errors.
#[mlir::op("mpi.wait", format = "`(` $req `)` attr-dict `:` type($req) (`->` type($retval)^)?", results(retval), effects())]
pub struct Wait<'a> {
    #[slot(req_ty)]
    pub req: ValueId,
    #[dtype(is = "!mpi.request")]
    pub req_ty: Type<'a>,
    #[dtype(is = "!mpi.retval")]
    pub retval: Vec<Type<'a>>,
}
