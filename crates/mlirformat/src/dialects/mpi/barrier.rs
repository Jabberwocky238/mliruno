use super::*;

/// Equivalent to `MPI_Barrier(comm)`
#[mlir::op(
    "mpi.barrier",
    format = "`(` $comm `)` attr-dict (`->` type($retval)^)?",
    traits(ReadsAny, WritesAny, AnyTypeOf<MPI_Comm>(comm), AnyTypeOf<MPI_Retval>(retval))
)]
pub struct BarrierOp {
    pub comm: ValueId,
    #[dtype(stripped = "!mpi.retval")]
    pub retval: Option<Type<'static>>,
}
