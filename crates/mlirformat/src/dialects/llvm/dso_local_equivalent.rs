#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.dso_local_equivalent`: Creates a LLVM dso_local_equivalent ptr
///
/// Creates an SSA value containing a pointer to a global value (function or
/// alias to function). It represents a function which is functionally
/// equivalent to a given function, but is always defined in the current
/// linkage unit. The target function may not have `extern_weak` linkage.
///
/// Examples:
///
/// ```mlir
/// llvm.mlir.global external constant @const() : i64 {
///   %0 = llvm.mlir.addressof @const : !llvm.ptr
///   %1 = llvm.ptrtoint %0 : !llvm.ptr to i64
///   %2 = llvm.dso_local_equivalent @func : !llvm.ptr
///   %4 = llvm.ptrtoint %2 : !llvm.ptr to i64
///   llvm.return %4 : i64
/// }
/// ```
#[mlir::op("llvm.dso_local_equivalent", format = "$function_name attr-dict `:` qualified(type($res))", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects(), ods("function_name" = C::FlatSymbolRef))]
pub struct DSOLocalEquivalentOp<'a> {
    pub function_name: Attribute<'a>,
    pub res: Type<'a>,
}
