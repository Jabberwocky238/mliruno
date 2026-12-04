#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.cancellation_point`: cancellation point directive
///
/// The cancellation point construct introduces a user-defined cancellation
/// point at which implicit or explicit tasks check if cancellation of the
/// innermost enclosing region of the type specified has been activated.
#[mlir::op("omp.cancellation_point", format = "`cancellation_construct_type` `(` custom<ClauseAttr>($cancel_directive) `)` attr-dict", ods("cancel_directive" = C::DialectCases("omp.cancellationconstructtype", Pick::OneOf(&["parallel", "loop", "sections", "taskgroup"]))))]
pub struct CancellationPointOp<'a> {
    #[attr(dialect = "omp<cancellationconstructtype")]
    pub cancel_directive: Attribute<'a>,
}
