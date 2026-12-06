use super::*;

#[mlir::op(
    "transform.xegpu.insert_prefetch",
    format = "$target `nb_prefetch` `=` ($dynamic_nb_prefetch^):($static_nb_prefetch)? attr-dict `:` functional-type(operands, results)",
    results(desc_op)
)]
pub struct InsertPrefetchOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(dynamic_nb_prefetch_ty)]
    pub dynamic_nb_prefetch: Option<ValueId>,
    #[attr(int = "i64")]
    pub static_nb_prefetch: Option<Attribute<'static>>,
    pub target_ty: Type<'static>,
    pub dynamic_nb_prefetch_ty: Option<Type<'static>>,
    pub desc_op: Type<'static>,
}
