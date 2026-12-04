#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.import_table`: Importing a table
///
/// Import a table from another module.
///
/// Example:
///
/// ```mlir
/// // Import the table `table` from `my_module` as @table_0
/// wasmssa.import_table "table" from "my_module" as @table_0 {type = !wasmssa<tabletype !wasmssa.funcref [2:]>}
/// ```
#[mlir::op("wasmssa.import_table", format = "$importName `from` $moduleName `as` $sym_name attr-dict")]
pub struct TableImportOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "moduleName")]
    pub module_name: Attribute<'a>,
    #[attr(name = "importName")]
    pub import_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
}
