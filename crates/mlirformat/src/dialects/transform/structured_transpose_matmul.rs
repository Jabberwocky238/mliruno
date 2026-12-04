#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Convert Linalg matmul ops to transposed variants.
///
/// By default the LHS matrix is transposed. Specify `<rhs>` to instead
/// transpose RHS matrix.
///
/// #### Return modes:
///
/// This operation fails if `target` is unsupported, i.e., not a
/// `linalg.matmul` or `linalg.batch_matmul`. Otherwise, the operation succeeds
/// and returns a handle to the transposed matmul op.
#[mlir::op("transform.structured.transpose_matmul", format = "$target (`<` $inputToTranspose^ `>`)? attr-dict `:` functional-type($target, $transformed)", results(transformed))]
pub struct TransposeMatmulOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(name = "inputToTranspose", int = "i32", default = "0")]
    pub input_to_transpose: Option<TransposeMatmulInput>,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}
