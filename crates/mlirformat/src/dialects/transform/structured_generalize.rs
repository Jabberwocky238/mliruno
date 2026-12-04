#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Transforms a named structured operation into the generic form with the
/// explicit attached region.
///
/// #### Return modes
///
/// This operation ignores non-Linalg ops and drops them in the return.
/// If all the operations referred to by the `target` handle generalize
/// properly, the transform succeeds. Otherwise the transform produces a
/// silenceable failure.  The return handle points to only the subset of
/// successfully produced equivalent generic operations, which can be empty or
/// contain the original ops if they were already in generic form.
#[mlir::op("transform.structured.generalize", format = "$target attr-dict `:` custom<SemiFunctionType>(type($target), type($transformed), \"false\")", results(transformed))]
pub struct GeneralizeOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}
