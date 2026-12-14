use super::*;

/// Equivalent to `MPI_Allgather(sendbuf, sendcount, sendtype, recvbuf, recvcount, recvtype, comm)`.
#[mlir::op(
    "mpi.allgather",
    format = "`(` $sendbuf `,` $recvbuf `,` $comm `)` attr-dict `:` type($sendbuf) `,` type($recvbuf) (`->` type($retval)^)?",
    traits(Reads(sendbuf), Writes(recvbuf), AnyMemRef(sendbuf, recvbuf), AnyTypeOf<MPI_Comm>(comm), AnyTypeOf<MPI_Retval>(retval))
)]
pub struct AllGatherOp {
    pub sendbuf: ValueId,
    pub recvbuf: ValueId,
    pub comm: ValueId,
    #[dtype(stripped = "!mpi.retval")]
    pub retval: Option<Type<'static>>,
}
