#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `mpi.comm_split`: Partition the group associated with the given communicator into disjoint subgroups
///
/// This operation splits the communicator into multiple sub-communicators.
/// The color value determines the group of processes that will be part of the
/// new communicator. The key value determines the rank of the calling process
/// in the new communicator.
///
/// This operation can optionally return an `!mpi.retval` value that can be used
/// to check for errors.
#[mlir::op("mpi.comm_split", format = "`(` $comm `,` $color `,` $key `)` attr-dict `:` type($retval, $newcomm)", results(retval, newcomm), effects(read(op), write(op)), kinds(operands = [K::Any, K::Integer, K::Integer]))]
pub struct CommSplitOp<'a> {
    #[slot(comm_ty)]
    pub comm: ValueId,
    #[slot(color_ty)]
    pub color: ValueId,
    #[slot(key_ty)]
    pub key: ValueId,
    #[dtype(is = "!mpi.comm")]
    pub comm_ty: Type<'a>,
    #[dtype(is = i32)]
    pub color_ty: Type<'a>,
    #[dtype(is = i32)]
    pub key_ty: Type<'a>,
    #[dtype(is = "!mpi.retval")]
    pub retval: Vec<Type<'a>>,
    #[dtype(is = "!mpi.comm")]
    pub newcomm: Type<'a>,
}
