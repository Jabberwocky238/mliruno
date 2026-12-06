use super::*;

#[mlir::op(
    "transform.match.param.cmpi",
    format = "$predicate $param `,` $reference attr-dict `:` type($param)",
    traits(SameTypeOperands)
)]
pub struct MatchParamCmpIOp {
    #[slot(param_ty)]
    pub param: ValueId,
    #[slot(reference_ty)]
    pub reference: ValueId,
    #[attr(int = "i32")]
    pub predicate: MatchCmpIPredicate,
    pub param_ty: Type<'static>,
    pub reference_ty: Type<'static>,
}
