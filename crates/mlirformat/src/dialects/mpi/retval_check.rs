#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `mpi.retval_check`: Check an MPI return value against an error class
///
/// This operation compares MPI status codes to known error class
/// constants such as `MPI_SUCCESS`, or `MPI_ERR_COMM`.
#[mlir::op("mpi.retval_check", format = "$val `=` $errclass attr-dict `:` type($res)", results(res), effects())]
pub struct RetvalCheckOp<'a> {
    #[slot(val_ty)]
    pub val: ValueId,
    #[attr(dialect = "mpi.errclass")]
    pub errclass: Attribute<'a>,
    #[dtype(is = "!mpi.retval")]
    pub val_ty: Type<'a>,
    #[dtype(is = i1)]
    pub res: Type<'a>,
}
