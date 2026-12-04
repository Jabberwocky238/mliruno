#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.int.sub`: integer subtraction
///
/// This operation represents (infinite-precision) integer subtraction.
/// The semantics are equivalent to the corresponding operator described in
/// the [SMT Ints theory](https://smtlib.cs.uiowa.edu/Theories/Ints.smt2) of the
/// SMT-LIB 2.7 standard.
#[mlir::op("smt.int.sub", format = "$lhs `,` $rhs attr-dict", results(result))]
pub struct IntSubOp<'a> {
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
