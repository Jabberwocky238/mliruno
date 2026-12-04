#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.ite`: an if-then-else function
///
/// This operation returns its second operand or its third operand depending on
/// whether its first operand is true or not. The semantics are equivalent to
/// the `ite` operator defined in the
/// [Core theory](https://smtlib.cs.uiowa.edu/Theories/Core.smt2) of the SMT-LIB
/// 2.7 standard.
#[mlir::op("smt.ite", format = "$cond `,` $thenValue `,` $elseValue attr-dict `:` qualified(type($result))", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct IteOp<'a> {
    #[slot(cond_ty)]
    pub cond: ValueId,
    #[slot(result, name = "thenValue")]
    pub then_value: ValueId,
    #[slot(result, name = "elseValue")]
    pub else_value: ValueId,
    #[dtype(is = "!smt.bool")]
    pub cond_ty: Type<'a>,
    pub result: Type<'a>,
}
