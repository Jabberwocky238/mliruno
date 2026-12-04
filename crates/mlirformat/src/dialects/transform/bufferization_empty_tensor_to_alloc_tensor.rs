#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Replace a tensor.empty with a bufferization.tensor_alloc.
///
/// #### Return modes
///
/// This operation consumes the `target` handle and produces the `transformed`
/// handle. `target` is expected to be a `tensor.empty` operation. The transform
/// always succeeds.
#[mlir::op("transform.bufferization.empty_tensor_to_alloc_tensor", format = "$target attr-dict `:` functional-type($target, $transformed)", results(transformed))]
pub struct EmptyTensorToAllocTensorOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[dtype(strip = "transform.op")]
    pub target_ty: Type<'a>,
    #[dtype(strip = "transform.op")]
    pub transformed: Type<'a>,
}
