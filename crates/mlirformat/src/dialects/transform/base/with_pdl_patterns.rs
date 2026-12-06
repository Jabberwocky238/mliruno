use super::*;

#[mlir::op(
    "transform.with_pdl_patterns",
    default_dialect = "transform",
    format = "($root^ `:` type($root))? attr-dict-with-keyword regions",
    traits(NoTerminator, PossibleTopLevelTransformOpTrait, SymbolTable)
)]
pub struct WithPDLPatternsOp {
    pub root: Option<ValueId>,
    #[region]
    pub body: RegionId,
}
