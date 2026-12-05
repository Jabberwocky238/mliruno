#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.call`: Calling a Wasm function
///
/// Emits a call to a defined function
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.call @func_0 : () -> i32
/// ```
#[mlir::op(
    "wasmssa.call",
    format = "$callee (`(`$operands^`)`)? attr-dict `:` functional-type($operands, $results)",
    results(results),
    ods("callee" = C::FlatSymbolRef),
    types(
        "operands" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            ),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::Int(
                Some(128),
                Some(Sign::Signless)
            ),
            Tp::Dialect("wasmssa.funcref"),
            Tp::Dialect("wasmssa.externref")
        ]),
        "results" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            ),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::Int(
                Some(128),
                Some(Sign::Signless)
            ),
            Tp::Dialect("wasmssa.funcref"),
            Tp::Dialect("wasmssa.externref")
        ])
    )
)]
pub struct FuncCallOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub callee: Attribute<'a>,
    pub operands_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept call_accept_0 {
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
        accept call_variant2_hand_cover_0 {
            input: r#"wasmssa.func @g() {
  wasmssa.return
}
wasmssa.func @f() {
  wasmssa.call @g : () -> ()
  wasmssa.return
}
"#,
            custom: r#"module {
  wasmssa.func @g() {
    wasmssa.return
  }
  wasmssa.func @f() {
    wasmssa.call @g : () -> ()
    wasmssa.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> (), sym_name = "g"}> ({
    "wasmssa.return"() : () -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> (), sym_name = "f"}> ({
    "wasmssa.call"() <{callee = @g}> : () -> ()
    "wasmssa.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::ArgAndResultAttrsOpInterface<'a> for FuncCallOp<'a> {}

impl<'a> crate::CallOpInterface<'a> for FuncCallOp<'a> {}
