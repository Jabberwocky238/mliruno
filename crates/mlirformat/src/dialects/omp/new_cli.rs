#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.new_cli`: Create a new Canonical Loop Info value.
///
/// Create a new CLI that can be passed as an argument to a CanonicalLoopOp
/// and to loop transformation operations to handle dependencies between
/// loop transformation operations.
#[mlir::op("omp.new_cli", format = "attr-dict", results(result))]
pub struct NewCliOp<'a> {
    #[dtype(is = "!omp.cli")]
    pub result: Type<'a>,
}
