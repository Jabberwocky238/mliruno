#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `mpi.error_class`: Get the error class from an error code, equivalent to the `MPI_Error_class` function
///
/// `MPI_Error_class` maps return values from MPI calls to a set of well-known
/// MPI error classes.
#[mlir::op("mpi.error_class", format = "$val attr-dict `:` type($val)", results(errclass), effects())]
pub struct ErrorClassOp<'a> {
    #[slot(val_ty)]
    pub val: ValueId,
    #[dtype(is = "!mpi.retval")]
    pub val_ty: Type<'a>,
    #[dtype(is = "!mpi.retval")]
    pub errclass: Type<'a>,
}
