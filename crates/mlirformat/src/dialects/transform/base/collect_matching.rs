use super::*;

#[mlir::op(
    "transform.collect_matching",
    format = "$matcher `in` $root attr-dict `:` functional-type($root, $results)",
    results(results)
)]
pub struct CollectMatchingOp {
    #[slot(root_ty)]
    pub root: ValueId,
    pub matcher: Attribute<'static>,
    pub root_ty: Type<'static>,
    pub results: Vec<Type<'static>>,
}
