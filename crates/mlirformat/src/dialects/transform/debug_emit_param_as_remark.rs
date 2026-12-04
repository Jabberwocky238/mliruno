#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.debug.emit_param_as_remark`: Prints the parameter as a diagnostic remark
///
/// This operation emits a diagnostic remark containing the string form of the
/// attributes associated with the parameter provided as attribute. It takes
/// as optional arguments:
///   - an additional message text to prepend;
///   - a handle pointing to operations the location of which will be used to
///     emit the diagnostic; if multiple operations are associated, the
///     diagnostic is emitted for all of their respective locations.
///
/// This operation always succeeds.
#[mlir::op("transform.debug.emit_param_as_remark", format = "$param (`,` $message^)? (`at` $anchor^)?attr-dict `:` type($param) (`,` type($anchor)^)?")]
pub struct EmitParamAsRemarkOp<'a> {
    #[slot(param_ty)]
    pub param: ValueId,
    #[slot(anchor_ty)]
    pub anchor: Vec<ValueId>,
    pub message: Option<Attribute<'a>>,
    pub param_ty: Type<'a>,
    pub anchor_ty: Vec<Type<'a>>,
}
