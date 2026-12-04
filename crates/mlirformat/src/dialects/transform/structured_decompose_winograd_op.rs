#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Decompose winograd operations. It will convert filter, input and output
/// transform operations into a combination of scf, tensor, and linalg
/// equivalent operations. Before applying this transform operations, users
/// need to tile winograd transform operations into supported sizes.
///
/// #### Return modes:
///
/// This operation fails if `target` is unsupported. Otherwise, the operation
/// succeeds and returns a handle of the sequence that replaces the original
/// operations.
#[mlir::op("transform.structured.decompose_winograd_op", format = "$target attr-dict `:` functional-type($target, $transformed)", results(transformed))]
pub struct DecomposeWinogradOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}
