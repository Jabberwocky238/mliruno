#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.constant`: Produce a constant boolean
///
/// Produces the constant expressions 'true' and 'false' as described in the
/// [Core theory](https://smtlib.cs.uiowa.edu/Theories/Core.smt2) of the SMT-LIB
/// Standard 2.7.
#[mlir::op("smt.constant", format = "$value attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects(), ods("value" = C::Bool))]
pub struct BoolConstantOp<'a> {
    pub value: Attribute<'a>,
    #[dtype(is = "!smt.bool")]
    pub result: Type<'a>,
}
