#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `mpi.init`: Initialize the MPI library, equivalent to `MPI_Init(NULL, NULL)`
///
/// This operation must preceed most MPI calls (except for very few exceptions,
/// please consult with the MPI specification on these).
///
/// Passing &argc, &argv is not supported currently.
///
/// This operation can optionally return an `!mpi.retval` value that can be used
/// to check for errors.
#[mlir::op("mpi.init", format = "attr-dict (`:` type($retval)^)?", results(retval), effects(read(op), write(op)))]
pub struct InitOp<'a> {
    #[dtype(is = "!mpi.retval")]
    pub retval: Vec<Type<'a>>,
}
