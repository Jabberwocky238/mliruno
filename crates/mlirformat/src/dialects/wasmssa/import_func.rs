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
#[mlir::op(
    "wasmssa.import_func",
    format = "$importName `from` $moduleName `as` $sym_name attr-dict",
    ods(
        "sym_name" = C::Str,
        "moduleName" = C::Str,
        "importName" = C::Str,
        "type" = C::Type(Some(TypeOf::Function))
    ),
    types("type" = Tp::Function)
)]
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

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept import_func_accept_0 {
            input: r#"wasmssa.func exported @callee(%arg0: !wasmssa<local ref to i32>) -> i32 {
%v0 = wasmssa.local_get %arg0 : ref to i32
wasmssa.return %v0 : i32
}

wasmssa.func exported @caller(%arg0: !wasmssa<local ref to i32>) -> i32 {
%v0 = wasmssa.local_get %arg0 : ref to i32
%0 = wasmssa.call @callee (%v0) : (i32) -> i32
wasmssa.return %0 : i32
}

wasmssa.import_func "foo" from "my_module" as @func_0 {sym_visibility = "nested", type = () -> (i32)}

wasmssa.func exported @user_of_func0() -> i32 {
%0 = wasmssa.call @func_0 : () -> i32
wasmssa.return %0 : i32
}
"#,
            custom: r#"module {
  wasmssa.func exported @callee(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    wasmssa.return %0 : i32
  }
  wasmssa.func exported @caller(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.call @callee(%0) : (i32) -> i32
    wasmssa.return %1 : i32
  }
  wasmssa.import_func "foo" from "my_module" as @func_0 {sym_visibility = "nested", type = () -> i32}
  wasmssa.func exported @user_of_func0() -> i32 {
    %0 = wasmssa.call @func_0 : () -> i32
    wasmssa.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (i32) -> i32, sym_name = "callee"}> ({
  ^bb0(%arg1: !wasmssa<local ref to i32>):
    %3 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i32>) -> i32
    "wasmssa.return"(%3) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i32) -> i32, sym_name = "caller"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i32>):
    %1 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i32>) -> i32
    %2 = "wasmssa.call"(%1) <{callee = @callee}> : (i32) -> i32
    "wasmssa.return"(%2) : (i32) -> ()
  }) : () -> ()
  "wasmssa.import_func"() <{importName = "foo", moduleName = "my_module", sym_name = "func_0", type = () -> i32}> {sym_visibility = "nested"} : () -> ()
  "wasmssa.func"() <{exported, functionType = () -> i32, sym_name = "user_of_func0"}> ({
    %0 = "wasmssa.call"() <{callee = @func_0}> : () -> i32
    "wasmssa.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept import_func_accept_1 {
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
        accept import_func_cover_0 {
            input: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (i32) -> i32, sym_name = "callee"}> ({
  ^bb0(%arg1: !wasmssa<local ref to i32>):
    %3 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i32>) -> i32
    "wasmssa.return"(%3) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i32) -> i32, sym_name = "caller"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i32>):
    %1 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i32>) -> i32
    %2 = "wasmssa.call"(%1) <{callee = @callee}> : (i32) -> i32
    "wasmssa.return"(%2) : (i32) -> ()
  }) : () -> ()
  "wasmssa.import_func"() <{importName = "foo", moduleName = "my_module", sym_name = "func_0", type = () -> i32, arg_attrs = []}> {sym_visibility = "nested"} : () -> ()
  "wasmssa.func"() <{exported, functionType = () -> i32, sym_name = "user_of_func0"}> ({
    %0 = "wasmssa.call"() <{callee = @func_0}> : () -> i32
    "wasmssa.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  wasmssa.func exported @callee(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    wasmssa.return %0 : i32
  }
  wasmssa.func exported @caller(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.call @callee(%0) : (i32) -> i32
    wasmssa.return %1 : i32
  }
  wasmssa.import_func "foo" from "my_module" as @func_0 {arg_attrs = [], sym_visibility = "nested", type = () -> i32}
  wasmssa.func exported @user_of_func0() -> i32 {
    %0 = wasmssa.call @func_0 : () -> i32
    wasmssa.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (i32) -> i32, sym_name = "callee"}> ({
  ^bb0(%arg1: !wasmssa<local ref to i32>):
    %3 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i32>) -> i32
    "wasmssa.return"(%3) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i32) -> i32, sym_name = "caller"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i32>):
    %1 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i32>) -> i32
    %2 = "wasmssa.call"(%1) <{callee = @callee}> : (i32) -> i32
    "wasmssa.return"(%2) : (i32) -> ()
  }) : () -> ()
  "wasmssa.import_func"() <{arg_attrs = [], importName = "foo", moduleName = "my_module", sym_name = "func_0", type = () -> i32}> {sym_visibility = "nested"} : () -> ()
  "wasmssa.func"() <{exported, functionType = () -> i32, sym_name = "user_of_func0"}> ({
    %0 = "wasmssa.call"() <{callee = @func_0}> : () -> i32
    "wasmssa.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept import_func_cover_1 {
            input: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (i32) -> i32, sym_name = "callee"}> ({
  ^bb0(%arg1: !wasmssa<local ref to i32>):
    %3 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i32>) -> i32
    "wasmssa.return"(%3) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i32) -> i32, sym_name = "caller"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i32>):
    %1 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i32>) -> i32
    %2 = "wasmssa.call"(%1) <{callee = @callee}> : (i32) -> i32
    "wasmssa.return"(%2) : (i32) -> ()
  }) : () -> ()
  "wasmssa.import_func"() <{importName = "foo", moduleName = "my_module", sym_name = "func_0", type = () -> i32, res_attrs = []}> {sym_visibility = "nested"} : () -> ()
  "wasmssa.func"() <{exported, functionType = () -> i32, sym_name = "user_of_func0"}> ({
    %0 = "wasmssa.call"() <{callee = @func_0}> : () -> i32
    "wasmssa.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  wasmssa.func exported @callee(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    wasmssa.return %0 : i32
  }
  wasmssa.func exported @caller(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.call @callee(%0) : (i32) -> i32
    wasmssa.return %1 : i32
  }
  wasmssa.import_func "foo" from "my_module" as @func_0 {res_attrs = [], sym_visibility = "nested", type = () -> i32}
  wasmssa.func exported @user_of_func0() -> i32 {
    %0 = wasmssa.call @func_0 : () -> i32
    wasmssa.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (i32) -> i32, sym_name = "callee"}> ({
  ^bb0(%arg1: !wasmssa<local ref to i32>):
    %3 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i32>) -> i32
    "wasmssa.return"(%3) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i32) -> i32, sym_name = "caller"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i32>):
    %1 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i32>) -> i32
    %2 = "wasmssa.call"(%1) <{callee = @callee}> : (i32) -> i32
    "wasmssa.return"(%2) : (i32) -> ()
  }) : () -> ()
  "wasmssa.import_func"() <{importName = "foo", moduleName = "my_module", res_attrs = [], sym_name = "func_0", type = () -> i32}> {sym_visibility = "nested"} : () -> ()
  "wasmssa.func"() <{exported, functionType = () -> i32, sym_name = "user_of_func0"}> ({
    %0 = "wasmssa.call"() <{callee = @func_0}> : () -> i32
    "wasmssa.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for FuncImportOp<'a> {}
