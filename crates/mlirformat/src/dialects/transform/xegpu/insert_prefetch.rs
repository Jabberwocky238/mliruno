use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.xegpu.insert_prefetch",
    format = "$target `nb_prefetch` `=` ($dynamic_nb_prefetch^):($static_nb_prefetch)? attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformHandleTypeInterface(desc_op), I64Attr(static_nb_prefetch))
)]
pub struct InsertPrefetchOp {
    pub target: ValueId,
    pub dynamic_nb_prefetch: Option<ValueId>,
    #[attr(int = "i64")]
    pub static_nb_prefetch: Option<Attr>,
    pub desc_op: Ty,
}
