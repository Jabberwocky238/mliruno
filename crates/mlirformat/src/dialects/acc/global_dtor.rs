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
#[mlir::op(
    "acc.global_dtor",
    format = "$sym_name $region attr-dict-with-keyword",
    traits(IsIsolatedFromAbove),
    ods("sym_name" = C::Str)
)]
pub struct GlobalDestructorOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub region: RegionId,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept global_dtor_accept_0 {
            input: r#"llvm.mlir.global external @globalvar() { acc.declare = #acc.declare<dataClause = acc_create> } : i32 {
  %0 = llvm.mlir.constant(0 : i32) : i32
  llvm.return %0 : i32
}

acc.global_ctor @acc_constructor {
  %0 = llvm.mlir.addressof @globalvar { acc.declare = #acc.declare<dataClause = acc_create> } : !llvm.ptr
  %1 = acc.create varPtr(%0 : !llvm.ptr) varType(i32) -> !llvm.ptr
  acc.declare_enter dataOperands(%1 : !llvm.ptr)
  acc.terminator
}

acc.global_dtor @acc_destructor {
  %0 = llvm.mlir.addressof @globalvar { acc.declare = #acc.declare<dataClause = acc_create> } : !llvm.ptr
  %1 = acc.getdeviceptr varPtr(%0 : !llvm.ptr) varType(i32) -> !llvm.ptr {dataClause = #acc<data_clause acc_create>}
  acc.declare_exit dataOperands(%1 : !llvm.ptr)
  acc.delete accPtr(%1 : !llvm.ptr)
  acc.terminator
}
"#,
            custom: r#"module {
  llvm.mlir.global external @globalvar() {acc.declare = #acc.declare<dataClause = acc_create>, addr_space = 0 : i32} : i32 {
    %0 = llvm.mlir.constant(0 : i32) : i32
    llvm.return %0 : i32
  }
  acc.global_ctor @acc_constructor {
    %0 = llvm.mlir.addressof @globalvar {acc.declare = #acc.declare<dataClause = acc_create>} : !llvm.ptr
    %1 = acc.create varPtr(%0 : !llvm.ptr) varType(i32) -> !llvm.ptr
    %2 = acc.declare_enter dataOperands(%1 : !llvm.ptr)
    acc.terminator
  }
  acc.global_dtor @acc_destructor {
    %0 = llvm.mlir.addressof @globalvar {acc.declare = #acc.declare<dataClause = acc_create>} : !llvm.ptr
    %1 = acc.getdeviceptr varPtr(%0 : !llvm.ptr) varType(i32) -> !llvm.ptr {dataClause = #acc<data_clause acc_create>}
    acc.declare_exit dataOperands(%1 : !llvm.ptr)
    acc.delete accPtr(%1 : !llvm.ptr)
    acc.terminator
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "globalvar", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %5 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    "llvm.return"(%5) : (i32) -> ()
  }) {acc.declare = #acc.declare<dataClause = acc_create>} : () -> ()
  "acc.global_ctor"() <{sym_name = "acc_constructor"}> ({
    %2 = "llvm.mlir.addressof"() <{global_name = @globalvar}> {acc.declare = #acc.declare<dataClause = acc_create>} : () -> !llvm.ptr
    %3 = "acc.create"(%2) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (!llvm.ptr) -> !llvm.ptr
    %4 = "acc.declare_enter"(%3) : (!llvm.ptr) -> !acc.declare_token
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "acc.global_dtor"() <{sym_name = "acc_destructor"}> ({
    %0 = "llvm.mlir.addressof"() <{global_name = @globalvar}> {acc.declare = #acc.declare<dataClause = acc_create>} : () -> !llvm.ptr
    %1 = "acc.getdeviceptr"(%0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (!llvm.ptr) -> !llvm.ptr
    "acc.declare_exit"(%1) <{operandSegmentSizes = array<i32: 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%1) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for GlobalDestructorOp<'a> {}
