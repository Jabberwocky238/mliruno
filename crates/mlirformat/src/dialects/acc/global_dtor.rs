#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.global_dtor`: Used to hold destruction operations associated with globals such as declare
///
/// The "acc.global_dtor" operation is used to capture OpenACC actions to apply
/// on globals (such as `acc declare`) at the exit from the implicit data
/// region. This operation is isolated and intended to be used in a module.
///
/// Example showing delete associated with `declare create` of global:
///
/// ```mlir
/// llvm.mlir.global external @globalvar() : i32 {
///   %0 = llvm.mlir.constant(0 : i32) : i32
///   llvm.return %0 : i32
/// }
/// acc.global_dtor @acc_destructor {
///   %0 = llvm.mlir.addressof @globalvar : !llvm.ptr
///   %1 = acc.getdeviceptr varPtr(%0 : !llvm.ptr) -> !llvm.ptr {dataClause = #acc<data_clause create>}
///   acc.declare_exit dataOperands(%1 : !llvm.ptr)
///   acc.delete accPtr(%1 : !llvm.ptr) {dataClause = #acc<data_clause create>}
/// }
/// ```
#[mlir::op("acc.global_dtor", format = "$sym_name $region attr-dict-with-keyword", traits(IsIsolatedFromAbove), ods("sym_name" = C::Str))]
pub struct GlobalDestructorOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub region: RegionId,
}
