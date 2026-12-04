#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `mpi.reduce_scatter_block`: Equivalent to `MPI_Reduce_scatter_block(sendbuf, recvbuf, recvcount, dtype, op, comm)`
///
/// MPI_Reduce_scatter_block first performs an element-wise reduction on the
/// sendbuf across all processes in the communicator, then scatters the result
/// by distributing equal-sized blocks to each process into recvbuf.
///
/// The `op` attribute specifies the reduction operation to be performed.
/// Currently only the `MPI_Op` predefined in the standard (e.g. `MPI_SUM`) are
/// supported.
///
/// This operation can optionally return an `!mpi.retval` value that can be used
/// to check for errors.
#[mlir::op("mpi.reduce_scatter_block", format = "`(` $sendbuf `,` $recvbuf `,` $op `,` $comm `)` attr-dict `:` type($sendbuf) `,` type($recvbuf) (`->` type($retval)^)?", results(retval), effects(read(operand = 0), write(operand = 1)), ods("op" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]) }), kinds(operands = [K::MemRef, K::MemRef, K::Any]))]
pub struct ReduceScatterBlockOp<'a> {
    #[slot(sendbuf_ty)]
    pub sendbuf: ValueId,
    #[slot(recvbuf_ty)]
    pub recvbuf: ValueId,
    #[slot(comm_ty)]
    pub comm: ValueId,
    #[attr(int = "i32")]
    pub op: MPI_ReductionOpEnum,
    pub sendbuf_ty: Type<'a>,
    pub recvbuf_ty: Type<'a>,
    #[dtype(is = "!mpi.comm")]
    pub comm_ty: Type<'a>,
    #[dtype(is = "!mpi.retval")]
    pub retval: Vec<Type<'a>>,
}
