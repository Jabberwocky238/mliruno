use super::*;

/// Get the error class from an error code, equivalent to the `MPI_Error_class` function
#[mlir::op(
    "mpi.error_class",
    format = "$val attr-dict `:` type($val)",
    traits(AnyTypeOf<MPI_Retval>(val, errclass))
)]
pub struct ErrorClassOp {
    #[dtype(stripped = "!mpi.retval")]
    pub val: ValueId,
    pub errclass: Type<'static>,
}
