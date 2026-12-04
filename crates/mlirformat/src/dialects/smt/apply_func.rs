#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.apply_func`: apply a function
///
/// This operation performs a function application as described in the
/// [SMT-LIB 2.7 standard](https://smt-lib.org/papers/smt-lib-reference-v2.7-r2025-02-05.pdf).
/// It is part of the language itself rather than a theory or logic.
#[mlir::op("smt.apply_func", format = "$func `(` $args `)` attr-dict `:` qualified(type($func))", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct ApplyFuncOp<'a> {
    #[slot(func_ty)]
    pub func: ValueId,
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    #[dtype(strip = "smt.func")]
    pub func_ty: Type<'a>,
    #[dtype(domain = func_ty)]
    pub args_ty: Vec<Type<'a>>,
    #[dtype(el = func_ty)]
    pub result: Type<'a>,
}
