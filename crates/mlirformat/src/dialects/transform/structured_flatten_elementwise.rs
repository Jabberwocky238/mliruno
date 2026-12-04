#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Flattens the iteration space and (applicable) operands of elementwise
/// linalg ops to a single dimension.
///
/// Returns one handle:
/// - Flattened linalg operation.
///
/// #### Return modes:
///
/// Returns a definite failure if target is not isolated from above.
/// Returns a silenceable failure if the pattern application failed.
#[mlir::op("transform.structured.flatten_elementwise", format = "$target attr-dict `:` functional-type($target, $transformed)", results(transformed))]
pub struct FlattenElementwiseLinalgOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}
