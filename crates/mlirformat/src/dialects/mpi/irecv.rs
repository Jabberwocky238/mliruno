#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `mpi.irecv`: Equivalent to `MPI_Irecv(ptr, size, dtype, source, tag, comm, &req)`
///
/// MPI_Irecv begins a non-blocking receive of `size` elements of type `dtype`
/// from rank `source`. The `tag` value and communicator enables the library to
/// determine the matching of multiple sends and receives between the same
/// ranks.
///
/// This operation can optionally return an `!mpi.retval` value that can be used
/// to check for errors.
#[mlir::op("mpi.irecv", format = "`(` $ref `,` $tag `,` $source `,` $comm`)` attr-dict `:` type($ref) `,` type($tag) `,` type($source)`->` type($retval, $req)", results(retval, req), effects(read(op), write(op), write(operand = 0)), kinds(operands = [K::MemRef, K::Integer, K::Integer, K::Any]))]
pub struct IRecvOp<'a> {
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
    #[dtype(is = "!mpi.request")]
    pub req: Type<'a>,
}
