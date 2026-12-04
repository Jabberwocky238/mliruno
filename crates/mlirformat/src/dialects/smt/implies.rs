#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.implies`: boolean implication
///
/// This operation performs a boolean implication. The semantics are equivalent
/// to the '=>' operator in the
/// [Core theory](https://smtlib.cs.uiowa.edu/Theories/Core.smt2) of the SMT-LIB
/// Standard 2.7.
#[mlir::op("smt.implies", format = "$lhs `,` $rhs attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct ImpliesOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    #[dtype(is = "!smt.bool")]
    pub lhs_ty: Type<'a>,
    #[dtype(is = "!smt.bool")]
    pub rhs_ty: Type<'a>,
    #[dtype(is = "!smt.bool")]
    pub result: Type<'a>,
}
