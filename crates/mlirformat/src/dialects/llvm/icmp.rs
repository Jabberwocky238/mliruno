#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (custom C++ syntax).
#[mlir::op("llvm.icmp", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameTypeOperands), effects())]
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
