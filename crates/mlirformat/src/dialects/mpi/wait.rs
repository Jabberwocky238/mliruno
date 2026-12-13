use super::*;

/// Equivalent to `MPI_Wait(req, MPI_STATUS_IGNORE)`
#[mlir::op(
    "mpi.wait",
    format = "`(` $req `)` attr-dict `:` type($req) (`->` type($retval)^)?"
)]
pub struct WaitOp {
    #[dtype(stripped = "!mpi.request")]
    pub req: ValueId,
    #[dtype(stripped = "!mpi.retval")]
    pub retval: Option<Type<'static>>,
}
