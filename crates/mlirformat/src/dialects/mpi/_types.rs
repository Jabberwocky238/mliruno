#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from mpi.gen.rs ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum MPI_ReductionOpEnum {
    #[serde(rename = "MPI_OP_NULL")]
    MPIOPNULL,
    #[serde(rename = "MPI_MAX")]
    MPIMAX,
    #[serde(rename = "MPI_MIN")]
    MPIMIN,
    #[serde(rename = "MPI_SUM")]
    MPISUM,
    #[serde(rename = "MPI_PROD")]
    MPIPROD,
    #[serde(rename = "MPI_LAND")]
    MPILAND,
    #[serde(rename = "MPI_BAND")]
    MPIBAND,
    #[serde(rename = "MPI_LOR")]
    MPILOR,
    #[serde(rename = "MPI_BOR")]
    MPIBOR,
    #[serde(rename = "MPI_LXOR")]
    MPILXOR,
    #[serde(rename = "MPI_BXOR")]
    MPIBXOR,
    #[serde(rename = "MPI_MINLOC")]
    MPIMINLOC,
    #[serde(rename = "MPI_MAXLOC")]
    MPIMAXLOC,
    #[serde(rename = "MPI_REPLACE")]
    MPIREPLACE,
}
