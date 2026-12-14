use super::*;

/// Equivalent to `MPI_Barrier(comm)`
#[mlir::op(
    "mpi.barrier",
    format = "`(` $comm `)` attr-dict (`->` type($retval)^)?",
    traits(ReadsAny, WritesAny)
)]
pub struct BarrierOp {
    pub comm: ValueId,
    #[dtype(stripped = "!mpi.retval")]
    pub retval: Option<Type<'static>>,
}
