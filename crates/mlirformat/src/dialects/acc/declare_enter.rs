#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.declare_enter`: declare directive - entry to implicit data region
///
/// The "acc.declare_enter" operation represents the OpenACC declare directive
/// and captures the entry semantics to the implicit data region.
/// This operation is modeled similarly to "acc.enter_data".
///
/// Example showing `acc declare create(a)`:
///
/// ```mlir
/// %0 = acc.create varPtr(%a : !llvm.ptr) -> !llvm.ptr
/// acc.declare_enter dataOperands(%0 : !llvm.ptr)
/// ```
#[mlir::op("acc.declare_enter", format = "oilist( `dataOperands` `(` $dataClauseOperands `:` type($dataClauseOperands) `)` ) attr-dict-with-keyword", results(token), effects(write(op, resource = "ConstructResource"), read(op, resource = "CurrentDeviceIdResource")))]
pub struct DeclareEnterOp<'a> {
    #[slot(data_clause_operands_ty, name = "dataClauseOperands")]
    pub data_clause_operands: Vec<ValueId>,
    pub data_clause_operands_ty: Vec<Type<'a>>,
    #[dtype(is = "!acc.declare_token")]
    pub token: Type<'a>,
}
