#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.taskyield`: taskyield construct
///
/// The taskyield construct specifies that the current task can be suspended
/// in favor of execution of a different task.
#[mlir::op("omp.taskyield", format = "attr-dict")]
pub struct TaskyieldOp<'a> {
}
