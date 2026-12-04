#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Rewrite a linalg.pack into tensor.pad + tensor.expand_shape + linalg.transpose.
///
/// #### Return modes
///
/// This operation ignores non-pack ops and drops them in the return. This
/// operation produces a silenceable failure if the rewrite fails for any
/// reason. If all the operations referred to by the `target` are rewritten,
/// the transform succeeds. Return handles to the newly produced pad,
/// expand_shape and transpose ops.
#[mlir::op("transform.structured.lower_pack", format = "$target attr-dict `:` functional-type($target, $pad_op $expand_shape_op $transpose_op)", results(pad_op, expand_shape_op, transpose_op))]
pub struct LowerPackOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(name = "lowerPadLikeWithInsertSlice", default = "true")]
    pub lower_pad_like_with_insert_slice: Option<Attribute<'a>>,
    #[dtype(strip = "transform.op")]
    pub target_ty: Type<'a>,
    #[dtype(strip = "transform.op")]
    pub pad_op: Type<'a>,
    #[dtype(strip = "transform.op")]
    pub expand_shape_op: Type<'a>,
    #[dtype(strip = "transform.op")]
    pub transpose_op: Type<'a>,
}
