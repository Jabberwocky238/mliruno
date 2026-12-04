#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.get_defining_op`: Get handle to the defining op of a value
///
/// The handle defined by this Transform op corresponds to the defining op of
/// the targeted value.
///
/// This transform produces a silenceable failure if the targeted value is a
/// block argument.
#[mlir::op("transform.get_defining_op", format = "$target attr-dict `:` functional-type($target, $result)", results(result), traits(NavigationTransformOpTrait), effects(custom))]
pub struct GetDefiningOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
    pub result: Type<'a>,
}
