#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ml_program.global_load_const`: Direct load a constant value from a global
///
/// Loads a constant (immutable) value from a global directly by symbol.
///
/// This op is only legal for globals that are not mutable and exists because
/// such a load can be considered to have no side effects.
///
/// Example:
///
/// ```mlir
/// %0 = ml_program.global_load_const @foobar : tensor<?xi32>
/// ```
#[mlir::op("ml_program.global_load_const", format = "$global `:` type($result) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("global" = C::SymbolRef))]
pub struct GlobalLoadConstOp<'a> {
    pub global: Attribute<'a>,
    pub result: Type<'a>,
}
