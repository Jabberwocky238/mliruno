#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.int.abs`: the absolute value of an Int
///
/// This operation represents the absolute value function for the `Int` sort.
/// The semantics are equivalent to the `abs` operator as described in the
/// [SMT Ints theory](https://smtlib.cs.uiowa.edu/Theories/Ints.smt2) of the
/// SMT-LIB 2.7 standard.
#[mlir::op("smt.int.abs", format = "$input attr-dict", results(result))]
pub struct IntAbsOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[dtype(is = "!smt.int")]
    pub input_ty: Type<'a>,
    #[dtype(is = "!smt.int")]
    pub result: Type<'a>,
}
