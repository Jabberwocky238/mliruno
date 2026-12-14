use super::*;

#[mlir::op(
    "transform.collect_matching",
    format = "$matcher `in` $root attr-dict `:` functional-type($root, $results)",
    traits(TransformHandleTypeInterface(root))
)]
pub struct CollectMatchingOp {
    pub root: ValueId,
    pub matcher: Attribute<'static>,
    pub results: Vec<Type<'static>>,
}
