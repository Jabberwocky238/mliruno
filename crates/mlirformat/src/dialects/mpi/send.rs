use super::*;

/// Equivalent to `MPI_Send(ptr, size, dtype, dest, tag, comm)`
#[mlir::op(
    "mpi.send",
    format = "`(` $ref `,` $tag `,` $dest `,` $comm `)` attr-dict `:` type($ref) `,` type($tag) `,` type($dest)(`->` type($retval)^)?",
    traits(Reads(ref_), ReadsAny, WritesAny)
)]
pub struct SendOp {
    #[name = "ref"]
    pub ref_: ValueId,
    pub tag: ValueId,
    pub dest: ValueId,
    pub comm: ValueId,
    #[dtype(stripped = "!mpi.retval")]
    pub retval: Option<Type<'static>>,
}
