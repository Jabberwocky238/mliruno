use super::*;

#[mlir::op(
    "transform.irdl.collect_matching",
    format = "`in` $root `:` functional-type(operands, results) attr-dict-with-keyword regions",
    results(matched),
    traits(NoTerminator, SymbolTable)
)]
pub struct IRDLCollectMatchingOp {
    #[slot(root_ty)]
    pub root: ValueId,
    #[region]
    pub body: RegionId,
    pub root_ty: Type<'static>,
    pub matched: Type<'static>,
}
