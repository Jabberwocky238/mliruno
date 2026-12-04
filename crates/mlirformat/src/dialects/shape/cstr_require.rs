#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.cstr_require`: Represents a runtime assertion that an i1 is `true`
///
/// Represents a runtime assertion that an i1 is true. It returns a
/// !shape.witness to order this assertion.
///
/// For simplicity, prefer using other cstr_* ops if they are available for a
/// given constraint.
///
/// Example:
/// ```mlir
/// %bool = ...
/// %w0 = shape.cstr_require %bool, "msg" // Passing if `%bool` is true.
/// ```
///
/// Since this op can be used to express many different possible assertions
/// (depending on whatever computation calculated `pred`), the `msg`
/// should clarify the nature of the assertion for users.
#[mlir::op("shape.cstr_require", format = "$pred `,` $msg attr-dict", results(result), ods("msg" = C::Str), kinds(operands = [K::Integer]))]
pub struct CstrRequireOp<'a> {
    #[slot(pred_ty)]
    pub pred: ValueId,
    pub msg: Attribute<'a>,
    #[dtype(is = i1)]
    pub pred_ty: Type<'a>,
    #[dtype(is = "!shape.witness")]
    pub result: Type<'a>,
}
