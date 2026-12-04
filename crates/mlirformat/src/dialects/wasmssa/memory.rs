#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.memory`: WebAssembly memory definition
///
/// Define a memory to be used by the program.
/// Multiple memories can be defined in the same module.
///
/// By default, `wasmssa.memory` have nested visibility. Memory exported by
/// the module are marked with the exported attribute. This gives them public
/// visibility.
///
///  Example:
///
/// ```mlir
///  // Define the `mem_0` (internal)  memory with defined size bounds of [0:65536]
///  wasmssa.memory @mem_0 !wasmssa<limit[0:65536]>
///
///  // Define the `mem_1` exported  memory with minimal size of 512
///  wasmssa.memory exported @mem_1 !wasmssa<limit[512:]>
/// ```
#[mlir::op("wasmssa.memory", format = "(`exported` $exported^)? $sym_name $limits attr-dict", ods("sym_name" = C::Str, "exported" = C::Unit))]
pub struct MemOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub limits: Attribute<'a>,
    pub exported: bool,
}
