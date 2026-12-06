use super::*;

#[mlir::op(
    "transform.structured.pack_transpose",
    format = "$target_pack_or_un_pack_op `with_compute_op` `(` $target_linalg_op `)` (`outer_perm` `=` $outer_perm^ )? (`inner_perm` `=` $inner_perm^ )? attr-dict `:` functional-type(operands, results)",
    results(packed_op, pack_op, un_pack_op),
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait)
)]
pub struct PackTransposeOp {
    #[slot(target_pack_or_un_pack_op_ty)]
    pub target_pack_or_un_pack_op: ValueId,
    #[slot(target_linalg_op_ty)]
    pub target_linalg_op: ValueId,
    #[attr(dense = "i64")]
    pub outer_perm: Option<Attribute<'static>>,
    #[attr(dense = "i64")]
    pub inner_perm: Option<Attribute<'static>>,
    pub target_pack_or_un_pack_op_ty: Type<'static>,
    pub target_linalg_op_ty: Type<'static>,
    pub packed_op: Type<'static>,
    pub pack_op: Type<'static>,
    pub un_pack_op: Type<'static>,
}
