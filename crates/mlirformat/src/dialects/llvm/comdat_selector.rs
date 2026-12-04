#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.comdat_selector`: LLVM dialect comdat selector declaration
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
#[mlir::op("llvm.comdat_selector", format = "$sym_name $comdat attr-dict", ods("sym_name" = C::Str, "comdat" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2, 3, 4]) }))]
pub struct ComdatSelectorOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(int = "i64")]
    pub comdat: Comdat,
}
