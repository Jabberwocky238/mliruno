use super::*;

#[mlir::op(
    "transform.irdl.collect_matching",
    format = "`in` $root `:` functional-type(operands, results) attr-dict-with-keyword regions",
    traits(NoTerminator, SymbolTable)
)]
pub struct IRDLCollectMatchingOp {
    pub root: ValueId,
    #[region]
    pub body: RegionId,
    pub matched: Type<'static>,
}
