use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.collect_matching",
    format = "$matcher `in` $root attr-dict `:` functional-type($root, $results)",
    traits(TransformOpInterface, TransformHandleTypeInterface(root), SymbolRefAttr(matcher))
)]
pub struct CollectMatchingOp {
    pub root: ValueId,
    pub matcher: Attr,
    pub results: Vec<Ty>,
}
