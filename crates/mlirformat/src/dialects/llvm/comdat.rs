#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.comdat`: LLVM dialect comdat region
///
/// Provides access to object file COMDAT section/group functionality.
///
/// Examples:
/// ```mlir
/// llvm.comdat @__llvm_comdat {
///   llvm.comdat_selector @any any
/// }
/// llvm.mlir.global internal constant @has_any_comdat(1 : i64) comdat(@__llvm_comdat::@any) : i64
/// ```
#[mlir::op("llvm.comdat", format = "$sym_name $body attr-dict", traits(NoRegionArguments, NoTerminator, SymbolTable), ods("sym_name" = C::Str))]
pub struct ComdatOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub body: RegionId,
}
