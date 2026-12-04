#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.master`: master construct
///
/// The master construct specifies a structured block that is executed by
/// the master thread of the team.
#[mlir::op("omp.master", format = "$region attr-dict")]
pub struct MasterOp<'a> {
    pub region: RegionId,
}
