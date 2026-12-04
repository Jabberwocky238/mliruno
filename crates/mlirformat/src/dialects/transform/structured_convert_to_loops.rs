#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// For operations that implement the `TilingInterface`, and implement
/// the `generateScalarImplementation` method, lowers the operation to
/// loops. The return handle points to all generated loops.
/// Fails if the payload ops cannot be lowered to loops.
#[mlir::op("transform.structured.convert_to_loops", format = "$target attr-dict `:` functional-type($target, $result)", results(result))]
pub struct ConvertToLoopsOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
    pub result: Type<'a>,
}
