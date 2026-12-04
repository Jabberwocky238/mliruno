#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.xor`: a boolean exclusive OR
///
/// This operation performs a boolean exclusive OR.
/// The semantics are equivalent to the 'xor' operator in the
/// [Core theory](https://smtlib.cs.uiowa.edu/Theories/Core.smt2).
/// of the SMT-LIB Standard 2.7.
///
/// It supports a variadic number of operands, but requires at least two.
/// This is because the operator is annotated with the `:left-assoc` attribute
/// which means that `op a b c` is equivalent to `(op (op a b) c)`.
#[mlir::op("smt.xor", format = "$inputs attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct XOrOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[dtype(is = "!smt.bool")]
    pub inputs_ty: Type<'a>,
    #[dtype(is = "!smt.bool")]
    pub result: Type<'a>,
}
