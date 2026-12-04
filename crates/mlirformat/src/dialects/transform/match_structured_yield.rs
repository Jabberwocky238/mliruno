#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.match.structured.yield`: Terminator for transform.match.structured blocks
///
/// Forwards the payload association from the operands to the results of the
/// parent op. Always succeeds.
#[mlir::op("transform.match.structured.yield", format = "$handles attr-dict (`:` type($handles)^)?")]
pub struct MatchStructuredYieldOp<'a> {
    #[slot(handles_ty)]
    pub handles: Vec<ValueId>,
    pub handles_ty: Vec<Type<'a>>,
}
