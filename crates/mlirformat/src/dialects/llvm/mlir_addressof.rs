#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.mlir.addressof`: Creates a pointer pointing to a global, alias or a function
///
/// Creates an SSA value containing a pointer to a global value (function,
/// variable or alias). The global value can be defined after its first
/// referenced. If the global value is a constant, storing into it is not
/// allowed.
///
/// Examples:
///
/// ```mlir
/// func @foo() {
///   // Get the address of a global variable.
///   %0 = llvm.mlir.addressof @const : !llvm.ptr
///
///   // Use it as a regular pointer.
///   %1 = llvm.load %0 : !llvm.ptr -> i32
///
///   // Get the address of a function.
///   %2 = llvm.mlir.addressof @foo : !llvm.ptr
///
///   // The function address can be used for indirect calls.
///   llvm.call %2() : !llvm.ptr, () -> ()
///
///   // Get the address of an aliased global.
///   %3 = llvm.mlir.addressof @const_alias : !llvm.ptr
/// }
///
/// // Define the global.
/// llvm.mlir.global @const(42 : i32) : i32
///
/// // Define an alias.
/// llvm.mlir.alias @const_alias : i32 {
///   %0 = llvm.mlir.addressof @const : !llvm.ptr
///   llvm.return %0 : !llvm.ptr
/// }
/// ```
#[mlir::op("llvm.mlir.addressof", format = "$global_name attr-dict `:` qualified(type($res))", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects(), ods("global_name" = C::FlatSymbolRef))]
pub struct AddressOfOp<'a> {
    pub global_name: Attribute<'a>,
    pub res: Type<'a>,
}
