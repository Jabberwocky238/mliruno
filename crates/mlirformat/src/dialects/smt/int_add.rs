#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.int.add`: integer addition
///
/// This operation represents (infinite-precision) integer addition.
/// The semantics are equivalent to the corresponding operator described in
/// the [SMT Ints theory](https://smtlib.cs.uiowa.edu/Theories/Ints.smt2) of the
/// SMT-LIB 2.7 standard.
#[mlir::op("smt.int.add", format = "$inputs attr-dict", results(result))]
pub struct IntAddOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[dtype(is = "!smt.int")]
    pub inputs_ty: Type<'a>,
    #[dtype(is = "!smt.int")]
    pub result: Type<'a>,
}
