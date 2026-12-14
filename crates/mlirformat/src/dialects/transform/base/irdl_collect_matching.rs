use super::*;

#[mlir::op(
    "transform.irdl.collect_matching",
    format = "`in` $root `:` functional-type(operands, results) attr-dict-with-keyword regions",
    traits(TransformOpInterface, NoTerminator, SymbolTable, TransformHandleTypeInterface(root), TransformHandleTypeInterface(matched))
)]
pub struct IRDLCollectMatchingOp {
    pub root: ValueId,
    pub body: RegionId,
    pub matched: Type<'static>,
}
