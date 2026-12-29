use super::*;

/// Check an MPI return value against an error class
#[mlir::op(
    "mpi.retval_check",
    format = "$val `=` $errclass attr-dict `:` type($res)",
    traits(AnyTypeOf<MPI_Retval>(val), I1(res))
)]
pub struct RetvalCheckOp {
    pub val: ValueId,
    pub errclass: MPI_ErrorClassEnum,
    pub res: Ty,
}
