use super::*;

/// Equivalent to `MPI_Recv(ptr, size, dtype, source, tag, comm, MPI_STATUS_IGNORE)`
#[mlir::op(
    "mpi.recv",
    format = "`(` $ref `,` $tag `,` $source `,` $comm `)` attr-dict `:` type($ref) `,` type($tag) `,` type($source) (`->` type($retval)^)?",
    traits(Writes(ref_), ReadsAny, WritesAny, AnyMemRef(ref_), I32(tag, source), AnyTypeOf<MPI_Comm>(comm), AnyTypeOf<MPI_Retval>(retval))
)]
pub struct RecvOp {
    #[name = "ref"]
    pub ref_: ValueId,
    pub tag: ValueId,
    pub source: ValueId,
    pub comm: ValueId,
    #[dtype(stripped = "!mpi.retval")]
    pub retval: Option<Type<'static>>,
}
