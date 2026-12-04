#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.import_mem`: Importing a memory
///
/// Import a memory from another module.
///
/// Example:
///
/// ```mlir
/// // Import the memory `mem` from `my_module` as @mem_0
/// wasmssa.import_mem "mem" from "my_module" as @mem_0 {limits = !wasmssa<limit[2:]>}
/// ```
#[mlir::op("wasmssa.import_mem", format = "$importName `from` $moduleName `as` $sym_name attr-dict", ods("sym_name" = C::Str, "moduleName" = C::Str, "importName" = C::Str))]
pub struct MemImportOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "moduleName")]
    pub module_name: Attribute<'a>,
    #[attr(name = "importName")]
    pub import_name: Attribute<'a>,
    pub limits: Attribute<'a>,
}
