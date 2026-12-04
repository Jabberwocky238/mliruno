#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.mlir.ifunc`: LLVM dialect ifunc
///
/// `llvm.mlir.ifunc` is a top level operation that defines a global ifunc.
/// It defines a new symbol and takes a symbol refering to a resolver function.
/// IFuncs can be called as regular functions. The function type is the same
/// as the IFuncType. The symbol is resolved at runtime by calling a resolver
/// function.
///
/// Examples:
///
/// ```mlir
/// // IFuncs resolve a symbol at runtime using a resovler function.
/// llvm.mlir.ifunc external @foo: !llvm.func<f32 (i64)>, !llvm.ptr @resolver
///
/// llvm.func @foo_1(i64) -> f32
/// llvm.func @foo_2(i64) -> f32
///
/// llvm.func @resolve_foo() -> !llvm.ptr attributes {
///   %0 = llvm.mlir.addressof @foo_2 : !llvm.ptr
///   %1 = llvm.mlir.addressof @foo_1 : !llvm.ptr
///
///   // ... Logic selecting from foo_{1, 2}
///
///   // Return function pointer to the selected function
///   llvm.return %7 : !llvm.ptr
/// }
///
/// llvm.func @use_foo() {
///   // IFuncs are called as regular functions
///   %res = llvm.call @foo(%value) : i64 -> f32
/// }
/// ```
#[mlir::op("llvm.mlir.ifunc", format = "custom<LLVMLinkage>($linkage) ($visibility_^)? ($unnamed_addr^)? $sym_name `:` $i_func_type `,` $resolver_type $resolver attr-dict", traits(IsIsolatedFromAbove), ods("sym_name" = C::Str, "i_func_type" = C::Type(None), "resolver" = C::FlatSymbolRef, "resolver_type" = C::Type(None), "dso_local" = C::Unit, "address_space" = C::Int { width: 32, sign: Sign::Signless, min: Some(0), cases: None }, "unnamed_addr" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2]) }, "visibility_" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2]) }))]
pub struct IFuncOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub i_func_type: Attribute<'a>,
    pub resolver: Attribute<'a>,
    pub resolver_type: Attribute<'a>,
    #[attr(dialect = "llvm.linkage")]
    pub linkage: Attribute<'a>,
    pub dso_local: bool,
    #[attr(int = "i32", default = "0")]
    pub address_space: Option<Attribute<'a>>,
    #[attr(int = "i64", default = "0")]
    pub unnamed_addr: Option<UnnamedAddr>,
    #[attr(int = "i64", default = "0")]
    pub visibility_: Option<Visibility>,
}
