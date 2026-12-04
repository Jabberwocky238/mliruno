#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.workdistribute`: workdistribute directive
///
/// workdistribute divides execution of the enclosed structured block into
/// separate units of work, each executed only once by each
/// initial thread in the league.
/// ```text
/// !$omp target teams
///     !$omp workdistribute
///     y = a * x + y
///     !$omp end workdistribute
/// !$omp end target teams
/// ```
#[mlir::op("omp.workdistribute", format = "$region attr-dict")]
pub struct WorkdistributeOp<'a> {
    pub region: RegionId,
}
