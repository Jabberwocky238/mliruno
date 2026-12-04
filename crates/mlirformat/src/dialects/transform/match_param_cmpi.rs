#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.match.param.cmpi`: Matches if two parameter lists are associated with the same value
///
/// Succeeds if all of the co-indexed values associated with the given
/// parameters relate as specified by the predicate (greater than, less than,
/// equal to, or their combinations). Comparison treats all values as signed.
/// Produces a silenceable failure otherwise.
#[mlir::op("transform.match.param.cmpi", format = "$predicate $param `,` $reference attr-dict `:` type($param)", traits(SameTypeOperands), effects(custom), ods("predicate" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2, 3, 4, 5]) }))]
pub struct MatchParamCmpIOp<'a> {
    #[slot(param_ty)]
    pub param: ValueId,
    #[slot(param_ty)]
    pub reference: ValueId,
    #[attr(int = "i32")]
    pub predicate: MatchCmpIPredicate,
    pub param_ty: Type<'a>,
}
