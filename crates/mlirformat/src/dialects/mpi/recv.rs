#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `mpi.recv`: Equivalent to `MPI_Recv(ptr, size, dtype, source, tag, comm, MPI_STATUS_IGNORE)`
///
/// MPI_Recv performs a blocking receive of `size` elements of type `dtype`
/// from rank `source`. The `tag` value and communicator enables the library to
/// determine the matching of multiple sends and receives between the same
/// ranks.
///
/// The MPI_Status is set to `MPI_STATUS_IGNORE`, as the status object
/// is not yet ported to MLIR.
///
/// This operation can optionally return an `!mpi.retval` value that can be used
/// to check for errors.
#[mlir::op("mpi.recv", format = "`(` $ref `,` $tag `,` $source `,` $comm `)` attr-dict `:` type($ref) `,` type($tag) `,` type($source) (`->` type($retval)^)?", results(retval), effects(read(op), write(op), write(operand = 0)), kinds(operands = [K::MemRef, K::Integer, K::Integer, K::Any]))]
pub struct RecvOp<'a> {
    #[slot(ref_ty, name = "ref")]
    pub ref_: ValueId,
    #[slot(tag_ty)]
    pub tag: ValueId,
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(comm_ty)]
    pub comm: ValueId,
    pub ref_ty: Type<'a>,
    #[dtype(is = i32)]
    pub tag_ty: Type<'a>,
    #[dtype(is = i32)]
    pub source_ty: Type<'a>,
    #[dtype(is = "!mpi.comm")]
    pub comm_ty: Type<'a>,
    #[dtype(is = "!mpi.retval")]
    pub retval: Vec<Type<'a>>,
}
