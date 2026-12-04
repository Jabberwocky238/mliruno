#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Try to eliminate all `tensor.empty` ops within the targeted op by replacing
/// them with another destination tensor.
///
/// "tensor.empty" ops cannot be bufferized. They can either be converted to
/// "bufferization.alloc_tensor" or replaced with another tensor (via this
/// transform). "tensor.empty" does not specify the contents of the returned
/// tensor so their results can be replaced with arbitrary tensor values as long
/// as the dimensions match.
///
/// This transformation looks for subset ops that insert a tensor that
/// originates from a "tensor.empty" (as per the reverse use-def chain). Such
/// "tensor.empty" ops are replaced with the destination subset.
///
/// Example:
///
/// ```text
/// %0 = tensor.empty() : tensor<5xf32>
/// %1 = linalg.fill ... outs(%0)
/// %2 = tensor.insert_slice %1 into %t[1][5][1]
/// ```
///
/// Is rewritten with:
/// ```text
/// %0 = tensor.extract_slice %t[1][5][1]
/// %1 = linalg.fill ... outs(%0)
/// %2 = tensor.insert_slice %1 into %t[1][5][1]
/// ```
///
/// In the above example, the subset op is "tensor.insert_slice". When tracing
/// back the reverse use-def chain of a the source, we end up at a
/// "tensor.empty" op.
///
/// The above example can bufferize without an allocation (in the absence of
/// other conflicts) because there is no longer a `tensor.empty` op.
///
/// See `-eliminate-empty-tensors` for more details.
///
/// #### Return modes
///
/// This transform reads the target handle and modifies the payload. It does
/// not produce any handle.
#[mlir::op("transform.bufferization.eliminate_empty_tensors", format = "$target attr-dict `:` type($target)")]
pub struct EliminateEmptyTensorsOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
}
