#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.int.div`: integer division
///
/// This operation represents (infinite-precision) integer division.
/// The semantics are equivalent to the corresponding operator described in
/// the [SMT Ints theory](https://smtlib.cs.uiowa.edu/Theories/Ints.smt2) of the
/// SMT-LIB 2.7 standard.
#[mlir::op("smt.int.div", format = "$lhs `,` $rhs attr-dict", results(result))]
pub struct IntDivOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    #[dtype(is = "!smt.int")]
    pub lhs_ty: Type<'a>,
    #[dtype(is = "!smt.int")]
    pub rhs_ty: Type<'a>,
    #[dtype(is = "!smt.int")]
    pub result: Type<'a>,
}
