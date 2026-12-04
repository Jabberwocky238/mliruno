#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.int.cmp`: integer comparison
///
/// This operation represents the comparison of (infinite-precision) integers.
/// The semantics are equivalent to the `<= (le)`, `< (lt)`, `>= (ge)`, or
/// `> (gt)` operator depending on the predicate (indicated in parentheses) as
/// described in the
/// [SMT Ints theory](https://smtlib.cs.uiowa.edu/Theories/Ints.smt2) of the
/// SMT-LIB 2.7 standard.
#[mlir::op("smt.int.cmp", format = "$pred $lhs `,` $rhs attr-dict", results(result))]
pub struct IntCmpOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    #[attr(int = "i64")]
    pub pred: IntPredicate,
    #[dtype(is = "!smt.int")]
    pub lhs_ty: Type<'a>,
    #[dtype(is = "!smt.int")]
    pub rhs_ty: Type<'a>,
    #[dtype(is = "!smt.bool")]
    pub result: Type<'a>,
}
