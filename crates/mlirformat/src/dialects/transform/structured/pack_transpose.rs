use super::*;

#[mlir::op(
    "transform.structured.pack_transpose",
    format = "$target_pack_or_un_pack_op `with_compute_op` `(` $target_linalg_op `)` (`outer_perm` `=` $outer_perm^ )? (`inner_perm` `=` $inner_perm^ )? attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformHandleTypeInterface(target_pack_or_un_pack_op), TransformHandleTypeInterface(target_linalg_op), TransformHandleTypeInterface(packed_op), TransformHandleTypeInterface(pack_op), TransformHandleTypeInterface(un_pack_op), PackTranspose(outer_perm, inner_perm), DenseI64ArrayAttr(outer_perm), DenseI64ArrayAttr(inner_perm))
)]
pub struct PackTransposeOp {
    pub target_pack_or_un_pack_op: ValueId,
    pub target_linalg_op: ValueId,
    #[attr(dense = "i64")]
    pub outer_perm: Option<Attribute<'static>>,
    #[attr(dense = "i64")]
    pub inner_perm: Option<Attribute<'static>>,
    pub packed_op: Type<'static>,
    pub pack_op: Type<'static>,
    pub un_pack_op: Type<'static>,
}
