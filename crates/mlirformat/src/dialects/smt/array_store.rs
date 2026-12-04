#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.array.store`: stores a value at a given index and returns the new array
///
/// This operation returns a new array which is the same as the 'array' operand
/// except that the value at the given 'index' is changed to the given 'value'.
/// The semantics are equivalent to the 'store' operator described in the
/// [SMT ArrayEx theory](https://smtlib.cs.uiowa.edu/Theories/ArraysEx.smt2) of
/// the SMT-LIB standard 2.7.
#[mlir::op("smt.array.store", format = "$array `[` $index `]` `,` $value attr-dict `:` qualified(type($array))", results(result))]
pub struct ArrayStoreOp<'a> {
    #[slot(result)]
    pub array: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[dtype(domain = result)]
    pub index_ty: Type<'a>,
    #[dtype(el = result)]
    pub value_ty: Type<'a>,
    #[dtype(strip = "smt.array")]
    pub result: Type<'a>,
}
