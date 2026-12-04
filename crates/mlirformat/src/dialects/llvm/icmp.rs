#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (custom C++ syntax).
#[mlir::op("llvm.icmp", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameTypeOperands), effects(), ods("predicate" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]) }))]
pub struct ICmpOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(lhs_ty)]
    pub rhs: ValueId,
    #[attr(int = "i64")]
    pub predicate: ICmpPredicate,
    pub lhs_ty: Type<'a>,
    #[dtype(i1 = lhs_ty)]
    pub res: Type<'a>,
}
