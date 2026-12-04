#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Lower a linalg.unpack into empty + linalg.transpose + tensor.collapse_shape +
/// tensor.extract_slice + linalg.copy.
///
/// #### Return modes
///
/// This operation ignores non-unpack ops and drops them in the return. This
/// operation produces a silenceable failure if the rewrite fails for any
/// reason. If all the operations referred to by the `target` are rewritten,
/// the transform succeeds. Return handles to the newly produced empty,
/// transpose, collapse_shape, extract_slice and copy ops.
#[mlir::op("transform.structured.lower_unpack", format = "$target attr-dict `:` functional-type($target, $empty_op $transpose_op $collapse_shape_op $extract_slice_op $copy_op)", results(empty_op, transpose_op, collapse_shape_op, extract_slice_op, copy_op))]
pub struct LowerUnPackOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(name = "lowerUnpadLikeWithExtractSlice", default = "true")]
    pub lower_unpad_like_with_extract_slice: Option<Attribute<'a>>,
    #[dtype(strip = "transform.op")]
    pub target_ty: Type<'a>,
    #[dtype(strip = "transform.op")]
    pub empty_op: Type<'a>,
    #[dtype(strip = "transform.op")]
    pub transpose_op: Type<'a>,
    #[dtype(strip = "transform.op")]
    pub collapse_shape_op: Type<'a>,
    #[dtype(strip = "transform.op")]
    pub extract_slice_op: Type<'a>,
    #[dtype(strip = "transform.op")]
    pub copy_op: Type<'a>,
}
