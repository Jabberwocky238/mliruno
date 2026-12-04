#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Interchanges the iterators of the operations pointed to by the target handle
/// using the iterator interchange attribute.
///
/// #### Return modes
///
/// This operation ignores non-linalg::Generic ops and drops them in the return.
/// This operation fails if the interchange attribute is invalid.
/// If all the operations referred to by the `target` handle interchange
/// properly, the transform succeeds.
/// If any interchange fails, the transform produces a definite failure.
/// The return handle points to only the subset of successfully produced
/// interchanged operations, which can be empty.
#[mlir::op("transform.structured.interchange", format = "$target (`iterator_interchange` `=` $iterator_interchange^)? attr-dict `:` custom<SemiFunctionType>(type($target), type($transformed), \"false\")", results(transformed))]
pub struct InterchangeOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(dense = "i64", default = "{}", optional)]
    pub iterator_interchange: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}
