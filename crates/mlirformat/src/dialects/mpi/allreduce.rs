use super::*;

/// Equivalent to `MPI_Allreduce(sendbuf, recvbuf, op, comm)`
#[mlir::op(
    "mpi.allreduce",
    format = "`(` $sendbuf `,` $recvbuf `,` $op `,` $comm `)` attr-dict `:` type($sendbuf) `,` type($recvbuf) (`->` type($retval)^)?",
    traits(Reads(sendbuf), Writes(recvbuf), AnyMemRef(sendbuf, recvbuf), AnyTypeOf<MPI_Comm>(comm), AnyTypeOf<MPI_Retval>(retval))
)]
pub struct AllReduceOp {
    pub sendbuf: ValueId,
    pub recvbuf: ValueId,
    pub op: MPI_ReductionOpEnum,
    pub comm: ValueId,
    #[dtype(stripped = "!mpi.retval")]
    pub retval: Option<Type<'static>>,
}
