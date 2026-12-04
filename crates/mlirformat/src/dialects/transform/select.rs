#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.select`: Select payload ops by name
///
/// The handle defined by this Transform op corresponds to all operations among
/// `target` that have the specified properties. Currently the following
/// properties are supported:
///
/// - `op_name`: The op must have the specified name.
///
/// The result payload ops are in the same relative order as the targeted ops.
/// This transform op reads the `target` handle and produces the `result`
/// handle. It reads the payload, but does not modify it.
#[mlir::op("transform.select", format = "$op_name `in` $target attr-dict `:` functional-type($target, $result)", results(result), traits(NavigationTransformOpTrait), effects(custom), ods("op_name" = C::Str))]
pub struct SelectOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub op_name: Attribute<'a>,
    pub target_ty: Type<'a>,
    pub result: Type<'a>,
}
