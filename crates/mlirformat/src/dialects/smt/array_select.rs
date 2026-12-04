#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.array.select`: get the value stored in the array at the given index
///
/// This operation is retuns the value stored in the given array at the given
/// index. The semantics are equivalent to the `select` operator defined in the
/// [SMT ArrayEx theory](https://smtlib.cs.uiowa.edu/Theories/ArraysEx.smt2) of
/// the SMT-LIB standard 2.7.
#[mlir::op("smt.array.select", format = "$array `[` $index `]` attr-dict `:` qualified(type($array))", results(result))]
pub struct ArraySelectOp<'a> {
    #[slot(array_ty)]
    pub array: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    #[dtype(strip = "smt.array")]
    pub array_ty: Type<'a>,
    #[dtype(domain = array_ty)]
    pub index_ty: Type<'a>,
    #[dtype(el = array_ty)]
    pub result: Type<'a>,
}
