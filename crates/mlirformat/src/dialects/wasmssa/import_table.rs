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
#[mlir::op(
    "wasmssa.import_table",
    format = "$importName `from` $moduleName `as` $sym_name attr-dict",
    ods(
        "sym_name" = C::Str,
        "moduleName" = C::Str,
        "importName" = C::Str
    ),
    types("type" = Tp::Dialect("wasmssa.tabletype"))
)]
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

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept import_table_accept_0 {
            input: r#"module {
  wasmssa.import_func "foo" from "my_module" as @func_0 {sym_visibility = "nested", type = (i32) -> ()}
  wasmssa.import_func "bar" from "my_module" as @func_1 {sym_visibility = "nested", type = (i32) -> ()}
  wasmssa.import_table "table" from "my_module" as @table_0 {sym_visibility = "nested", type = !wasmssa<tabletype !wasmssa.funcref [2:]>}
  wasmssa.import_mem "mem" from "my_module" as @mem_0 {limits = !wasmssa<limit[2:]>, sym_visibility = "nested"}
  wasmssa.import_global "glob" from "my_module" as @global_0 : i32
  wasmssa.import_global "glob_mut" from "my_other_module" as @global_1 mutable : i32
}
"#,
            custom: r#"module {
  wasmssa.import_func "foo" from "my_module" as @func_0 {sym_visibility = "nested", type = (i32) -> ()}
  wasmssa.import_func "bar" from "my_module" as @func_1 {sym_visibility = "nested", type = (i32) -> ()}
  wasmssa.import_table "table" from "my_module" as @table_0 {sym_visibility = "nested", type = !wasmssa<tabletype !wasmssa.funcref [2:]>}
  wasmssa.import_mem "mem" from "my_module" as @mem_0 {limits = !wasmssa<limit[2:]>, sym_visibility = "nested"}
  wasmssa.import_global "glob" from "my_module" as @global_0 : i32
  wasmssa.import_global "glob_mut" from "my_other_module" as @global_1 mutable : i32
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.import_func"() <{importName = "foo", moduleName = "my_module", sym_name = "func_0", type = (i32) -> ()}> {sym_visibility = "nested"} : () -> ()
  "wasmssa.import_func"() <{importName = "bar", moduleName = "my_module", sym_name = "func_1", type = (i32) -> ()}> {sym_visibility = "nested"} : () -> ()
  "wasmssa.import_table"() <{importName = "table", moduleName = "my_module", sym_name = "table_0", type = !wasmssa<tabletype !wasmssa.funcref [2:]>}> {sym_visibility = "nested"} : () -> ()
  "wasmssa.import_mem"() <{importName = "mem", limits = !wasmssa<limit[2:]>, moduleName = "my_module", sym_name = "mem_0"}> {sym_visibility = "nested"} : () -> ()
  "wasmssa.import_global"() <{importName = "glob", moduleName = "my_module", sym_name = "global_0", type = i32}> : () -> ()
  "wasmssa.import_global"() <{importName = "glob_mut", isMutable, moduleName = "my_other_module", sym_name = "global_1", type = i32}> : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for TableImportOp<'a> {}
