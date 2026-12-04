#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `mpi.allgather`: Equivalent to `MPI_Allgather(sendbuf, sendcount, sendtype,                                  recvbuf, recvcount, recvtype,                                  comm)`.
///
/// MPI_Allgather collects data from all processes in a given communicator and
/// stores the gathered data in the receive buffer of each process.
///
/// Each process contributes the same amount of data defined by `sendbuf`.
/// The MPI call specifies the number of elements contributed by each process
/// via the `recvcount` parameter. However, this operation, assumes `recvbuf`
/// to be sufficiently large to hold the data contributed by all processes.
/// Therefore, `recvcount` is implicitly defined as
/// `num_elements(recvbuf) / MPI_Comm_size(comm)`.
///
/// This operation may optionally return an !mpi.retval value, which can be
/// used for error checking.
#[mlir::op("mpi.allgather", format = "`(` $sendbuf `,` $recvbuf `,` $comm `)` attr-dict `:` type($sendbuf) `,` type($recvbuf) (`->` type($retval)^)?", results(retval), effects(read(operand = 0), write(operand = 1)), kinds(operands = [K::MemRef, K::MemRef, K::Any]))]
pub struct AllGatherOp<'a> {
    #[slot(sendbuf_ty)]
    pub sendbuf: ValueId,
    #[slot(recvbuf_ty)]
    pub recvbuf: ValueId,
    #[slot(comm_ty)]
    pub comm: ValueId,
    pub sendbuf_ty: Type<'a>,
    pub recvbuf_ty: Type<'a>,
    #[dtype(is = "!mpi.comm")]
    pub comm_ty: Type<'a>,
    #[dtype(is = "!mpi.retval")]
    pub retval: Vec<Type<'a>>,
}
