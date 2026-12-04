#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ml_program.token`: Produces a new token value
///
/// Token values are used to chain side effecting ops in a graph so as to
/// establish an execution order. This op produces a token.
#[mlir::op("ml_program.token", format = "attr-dict", results(token), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct TokenOp<'a> {
    #[dtype(is = "!ml_program.token")]
    pub token: Type<'a>,
}
