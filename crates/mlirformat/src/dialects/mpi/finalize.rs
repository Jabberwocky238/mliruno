use super::*;

/// Finalize the MPI library, equivalent to `MPI_Finalize()`
#[mlir::op(
    "mpi.finalize",
    format = "attr-dict (`:` type($retval)^)?",
    traits(ReadsAny, WritesAny)
)]
pub struct FinalizeOp {
    #[dtype(stripped = "!mpi.retval")]
    pub retval: Option<Type<'static>>,
}
