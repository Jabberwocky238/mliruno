use super::*;

#[mlir::op(
    "transform.with_pdl_patterns",
    default_dialect = "transform",
    format = "($root^ `:` type($root))? attr-dict-with-keyword regions",
    traits(NoTerminator, PossibleTopLevelTransformOpTrait, SymbolTable, WithPdlPatterns(body))
)]
pub struct WithPDLPatternsOp {
    pub root: Option<ValueId>,
    pub body: RegionId,
}
