use super::*;

/// Equivalent to `MPI_Allgather(sendbuf, sendcount, sendtype, recvbuf, recvcount, recvtype, comm)`.
#[mlir::op(
    "mpi.allgather",
    format = "`(` $sendbuf `,` $recvbuf `,` $comm `)` attr-dict `:` type($sendbuf) `,` type($recvbuf) (`->` type($retval)^)?"
)]
pub struct AllGatherOp {
    pub sendbuf: ValueId,
    pub recvbuf: ValueId,
    pub comm: ValueId,
    #[dtype(stripped = "!mpi.retval")]
    pub retval: Option<Type<'static>>,
}
