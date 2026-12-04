#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.cancel`: cancel directive
///
/// The cancel construct activates cancellation of the innermost enclosing
/// region of the type specified.
#[mlir::op("omp.cancel", format = "`cancellation_construct_type` `(` custom<ClauseAttr>($cancel_directive) `)` oilist( `if` `(` $if_expr `)` ) attr-dict", ods("cancel_directive" = C::DialectCases("omp.cancellationconstructtype", Pick::OneOf(&["parallel", "loop", "sections", "taskgroup"]))))]
pub struct CancelOp<'a> {
    #[slot(if_expr_ty)]
    pub if_expr: Vec<ValueId>,
    #[attr(dialect = "omp<cancellationconstructtype")]
    pub cancel_directive: Attribute<'a>,
    #[dtype(is = i1)]
    pub if_expr_ty: Type<'a>,
}
