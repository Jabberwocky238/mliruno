#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Checks if the payload op has any sparse inputs and/or outputs.
#[mlir::op("transform.sparse_tensor.match.sparse_inout", format = "$target attr-dict `:` custom<SemiFunctionType>(type($target), type($result), \"false\")", results(result))]
pub struct MatchSparseInOut<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
    pub result: Type<'a>,
}
