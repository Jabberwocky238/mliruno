#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `mpi.isend`: Equivalent to `MPI_Isend(ptr, size, dtype, dest, tag, comm)`
///
/// MPI_Isend begins a non-blocking send of `size` elements of type `dtype` to
/// rank `dest`. The `tag` value and communicator enables the library to
/// determine the matching of multiple sends and receives between the same
/// ranks.
///
/// This operation can optionally return an `!mpi.retval` value that can be used
/// to check for errors.
#[mlir::op("mpi.isend", format = "`(` $ref `,` $tag `,` $dest `,` $comm`)` attr-dict `:` type($ref) `,` type($tag) `,` type($dest) `->` type($retval, $req)", results(retval, req), effects(read(op), write(op), read(operand = 0)), kinds(operands = [K::MemRef, K::Integer, K::Integer, K::Any]))]
pub struct ISendOp<'a> {
    #[slot(ref_ty, name = "ref")]
    pub ref_: ValueId,
    #[slot(tag_ty)]
    pub tag: ValueId,
    #[slot(dest_ty)]
    pub dest: ValueId,
    #[slot(comm_ty)]
    pub comm: ValueId,
    pub ref_ty: Type<'a>,
    #[dtype(is = i32)]
    pub tag_ty: Type<'a>,
    #[dtype(is = i32)]
    pub dest_ty: Type<'a>,
    #[dtype(is = "!mpi.comm")]
    pub comm_ty: Type<'a>,
    #[dtype(is = "!mpi.retval")]
    pub retval: Vec<Type<'a>>,
    #[dtype(is = "!mpi.request")]
    pub req: Type<'a>,
}
