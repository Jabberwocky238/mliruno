#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Transforms a generic operation into the equivalent named or category form.
///
/// By default, operations are specialized into named forms.
///
/// #### Return modes
///
/// This operation ignores non-Linalg ops and drops them in the return. If all
/// the operations referred to by the `target` handle specialize, the transform
/// succeeds; otherwise, the operation produces a silenceable failure. The return
/// handle points to only the subset of successfully produced equivalent specialized
/// operations, which can be empty or contain the original ops if they were already
/// in the target form.
#[mlir::op("transform.structured.specialize", format = "$target attr-dict `:` custom<SemiFunctionType>(type($target), type($transformed), \"false\")", results(transformed))]
pub struct SpecializeOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(default = "false")]
    pub emit_category: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}
