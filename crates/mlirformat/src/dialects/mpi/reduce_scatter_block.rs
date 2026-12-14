use super::*;

/// Equivalent to `MPI_Reduce_scatter_block(sendbuf, recvbuf, recvcount, dtype, op, comm)`
#[mlir::op(
    "mpi.reduce_scatter_block",
    format = "`(` $sendbuf `,` $recvbuf `,` $op `,` $comm `)` attr-dict `:` type($sendbuf) `,` type($recvbuf) (`->` type($retval)^)?",
    traits(SameBufferElementType(sendbuf, recvbuf), Reads(sendbuf), Writes(recvbuf), AnyTypeOf<AnyNon0RankedMemRef>(sendbuf, recvbuf), AnyTypeOf<MPI_Comm>(comm), AnyTypeOf<MPI_Retval>(retval))
)]
pub struct ReduceScatterBlockOp {
    pub sendbuf: ValueId,
    pub recvbuf: ValueId,
    pub op: MPI_ReductionOpEnum,
    pub comm: ValueId,
    #[dtype(stripped = "!mpi.retval")]
    pub retval: Option<Type<'static>>,
}
