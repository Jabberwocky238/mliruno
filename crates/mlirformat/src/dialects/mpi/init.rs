use super::*;

/// Initialize the MPI library, equivalent to `MPI_Init(NULL, NULL)`
#[mlir::op(
    "mpi.init",
    format = "attr-dict (`:` type($retval)^)?",
    traits(ReadsAny, WritesAny, AnyTypeOf<MPI_Retval>(retval))
)]
pub struct InitOp {
    #[dtype(stripped = "!mpi.retval")]
    pub retval: Option<Type<'static>>,
}
