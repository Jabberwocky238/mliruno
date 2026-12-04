#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.bv.cmp`: compare bit-vectors interpreted as signed or unsigned
///
/// This operation compares bit-vector values, interpreting them as signed or
/// unsigned values depending on the predicate. The semantics are equivalent to
/// the `bvslt`, `bvsle`, `bvsgt`, `bvsge`, `bvult`, `bvule`, `bvugt`, or
/// `bvuge` operator defined in the SMT-LIB 2.7 standard depending on the
/// specified predicate. More precisely in the
/// [theory of FixedSizeBitVectors](https://smtlib.cs.uiowa.edu/Theories/FixedSizeBitVectors.smt2)
/// and the [QF_BV logic](https://smtlib.cs.uiowa.edu/Logics/QF_BV.smt2)
/// describing closed quantifier-free formulas over the theory of fixed-size
/// bit-vectors.
#[mlir::op("smt.bv.cmp", format = "$pred $lhs `,` $rhs attr-dict `:` qualified(type($lhs))", results(result))]
pub struct BVCmpOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(lhs_ty)]
    pub rhs: ValueId,
    #[attr(int = "i64")]
    pub pred: BVCmpPredicate,
    #[dtype(strip = "smt.bv")]
    pub lhs_ty: Type<'a>,
    #[dtype(is = "!smt.bool")]
    pub result: Type<'a>,
}
