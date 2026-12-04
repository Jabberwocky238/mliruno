#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `mpi.comm_rank`: Get the current rank, equivalent to `MPI_Comm_rank(comm, &rank)`
///
/// This operation can optionally return an `!mpi.retval` value that can be used
/// to check for errors.
#[mlir::op("mpi.comm_rank", format = "`(` $comm `)` attr-dict `:` type($retval, $rank)", results(retval, rank), effects())]
pub struct CommRankOp<'a> {
    #[slot(comm_ty)]
    pub comm: ValueId,
    #[dtype(is = "!mpi.comm")]
    pub comm_ty: Type<'a>,
    #[dtype(is = "!mpi.retval")]
    pub retval: Vec<Type<'a>>,
    #[dtype(is = i32)]
    pub rank: Type<'a>,
}
