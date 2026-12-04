#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.import_func`: Importing a function variable
///
/// Imports a function from another module
///
/// Example:
///
/// ```mlir
/// // Imports foo(i32) -> () from the module my_module
/// wasmssa.import_func "foo" from "my_module" as @func_0 {sym_visibility = "nested", type = (i32) -> ()}
/// ```
#[mlir::op("wasmssa.import_func", format = "$importName `from` $moduleName `as` $sym_name attr-dict", ods("sym_name" = C::Str, "moduleName" = C::Str, "importName" = C::Str, "type" = C::Type(Some(TypeOf::Function))))]
pub struct FuncImportOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "moduleName")]
    pub module_name: Attribute<'a>,
    #[attr(name = "importName")]
    pub import_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
}
