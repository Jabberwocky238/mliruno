use super::*;

/// Equivalent to `MPI_Wait(req, MPI_STATUS_IGNORE)`
#[mlir::op(
    "mpi.wait",
    format = "`(` $req `)` attr-dict `:` type($req) (`->` type($retval)^)?",
    traits(AnyTypeOf<MPI_Request>(req), AnyTypeOf<MPI_Retval>(retval))
)]
pub struct WaitOp {
    #[dtype(stripped = RequestType)]
    pub req: ValueId,
    #[dtype(stripped = RetvalType)]
    pub retval: Option<Ty>,
}
