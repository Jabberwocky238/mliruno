#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.declare_exit`: declare directive - exit from implicit data region
///
/// The "acc.declare_exit" operation represents the OpenACC declare directive
/// and captures the exit semantics from the implicit data region.
/// This operation is modeled similarly to "acc.exit_data".
///
/// Example showing `acc declare device_resident(a)`:
///
/// ```mlir
/// %0 = acc.getdeviceptr varPtr(%a : !llvm.ptr) -> !llvm.ptr {dataClause = #acc<data_clause declare_device_resident>}
/// acc.declare_exit dataOperands(%0 : !llvm.ptr)
/// acc.delete accPtr(%0 : !llvm.ptr) {dataClause = #acc<data_clause declare_device_resident>}
/// ```
#[mlir::op("acc.declare_exit", format = "oilist( `token` `(` $token `)` | `dataOperands` `(` $dataClauseOperands `:` type($dataClauseOperands) `)` ) attr-dict-with-keyword", traits(AttrSizedOperandSegments), effects(write(op, resource = "ConstructResource"), read(op, resource = "CurrentDeviceIdResource")))]
pub struct DeclareExitOp<'a> {
    #[slot(token_ty)]
    pub token: Vec<ValueId>,
    #[slot(data_clause_operands_ty, name = "dataClauseOperands")]
    pub data_clause_operands: Vec<ValueId>,
    #[dtype(is = "!acc.declare_token")]
    pub token_ty: Type<'a>,
    pub data_clause_operands_ty: Vec<Type<'a>>,
}
