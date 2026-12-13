use super::*;

/// Check an MPI return value against an error class
#[mlir::op(
    "mpi.retval_check",
    format = "$val `=` $errclass attr-dict `:` type($res)"
)]
pub struct RetvalCheckOp {
    pub val: ValueId,
    #[attr(dialect = "mpi.errclass")]
    pub errclass: Attribute<'static>,
    pub res: Type<'static>,
}
