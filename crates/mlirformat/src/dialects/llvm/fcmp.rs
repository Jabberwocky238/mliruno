#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (custom C++ syntax).
#[mlir::op("llvm.fcmp", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameTypeOperands), effects())]
pub struct FCmpOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(lhs_ty)]
    pub rhs: ValueId,
    #[attr(int = "i64")]
    pub predicate: FCmpPredicate,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'a>>,
    pub lhs_ty: Type<'a>,
    #[dtype(i1 = lhs_ty)]
    pub res: Type<'a>,
}
