use super::*;

#[mlir::op(
    "transform.match.param.cmpi",
    format = "$predicate $param `,` $reference attr-dict `:` type($param)",
    traits(TransformOpInterface, SameTypeOperands)
)]
pub struct MatchParamCmpIOp {
    pub param: ValueId,
    pub reference: ValueId,
    pub predicate: MatchCmpIPredicate,
}
