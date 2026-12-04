#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Represents a Wasm function definition.
///
/// In Wasm function, locals and function arguments are interchangeable.
/// They are for instance both accessed using `local.get` instruction.
///
/// On the other hand, a function type is defined as a pair of tuples of Wasm value types.
/// To model this, the wasm.func operation has:
///
/// - A function type that represents the corresponding Wasm type (tuples of value types)
///
/// - Arguments of the entry block of type `!wasm<local T>`, with T the corresponding type
///  in the function type.
///
/// By default, `wasmssa.func` have nested visibility. Functions exported by the module
/// are marked with the exported attribute. This gives them public visibility.
///
///  Example:
///
/// ```mlir
///  // Internal function with no arguments that returns a float32
///  wasmssa.func @my_f32_func() -> f32
///
///  // Exported function with no arguments that returns a float32
///  wasmssa.func exported @my_f32_func() -> f32
///
///  // A function that takes a local ref argument
///  wasmssa.func @i64_wrap(%a: !wasmssa<local ref to i64>) -> i32
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "wasmssa.func",
    traits(
        AffineScope,
        AutomaticAllocationScope,
        IsIsolatedFromAbove
    ),
    ods(
        "sym_name" = C::Str,
        "functionType" = C::Type(Some(TypeOf::Function)),
        "exported" = C::Unit
    ),
    types("functionType" = Tp::Function)
)]
pub struct FuncOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "functionType")]
    pub function_type: Attribute<'a>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub exported: bool,
    pub body: RegionId,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept func_accept_0 {
            input: r#"wasmssa.func @promote_f32_to_f64() -> f64 {
  %0 = wasmssa.const 3.14 : f32
  %1 = wasmssa.promote %0 : f32 to f64
  wasmssa.return %1 : f64
}
"#,
            custom: r#"module {
  wasmssa.func @promote_f32_to_f64() -> f64 {
    %0 = wasmssa.const 3.140000e+00 : f32
    %1 = wasmssa.promote %0 : f32 to f64
    wasmssa.return %1 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> f64, sym_name = "promote_f32_to_f64"}> ({
    %0 = "wasmssa.const"() <{value = 3.140000e+00 : f32}> : () -> f32
    %1 = "wasmssa.promote"(%0) : (f32) -> f64
    "wasmssa.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_accept_1 {
            input: r#"module {
  wasmssa.func @func_0() -> f32 {
    %0 = wasmssa.const 2.240000e+00 : f64
    %1 = wasmssa.demote %0 : f64 to f32
    wasmssa.return %1 : f32
  }
}
"#,
            custom: r#"module {
  wasmssa.func @func_0() -> f32 {
    %0 = wasmssa.const 2.240000e+00 : f64
    %1 = wasmssa.demote %0 : f64 to f32
    wasmssa.return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> f32, sym_name = "func_0"}> ({
    %0 = "wasmssa.const"() <{value = 2.240000e+00 : f64}> : () -> f64
    %1 = "wasmssa.demote"(%0) : (f64) -> f32
    "wasmssa.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_accept_2 {
            input: r#"module {
  wasmssa.func @i64_wrap(%arg0: !wasmssa<local ref to i64>) -> i32 {
    %0 = wasmssa.local_get %arg0 :  ref to i64
    %1 = wasmssa.wrap %0 : i64 to i32
    wasmssa.return %1 : i32
  }
}
"#,
            custom: r#"module {
  wasmssa.func @i64_wrap(%arg0: !wasmssa<local ref to i64>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.wrap %0 : i64 to i32
    wasmssa.return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = (i64) -> i32, sym_name = "i64_wrap"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i64>) -> i64
    %1 = "wasmssa.wrap"(%0) : (i64) -> i32
    "wasmssa.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_0 {
            input: r#"wasmssa.func exported @clz_i32(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %v0 = wasmssa.local_get %arg0 : ref to i32
    %op = wasmssa.clz %v0 : i32
    wasmssa.return %op : i32
}
"#,
            custom: r#"module {
  wasmssa.func exported @clz_i32(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.clz %0 : i32
    wasmssa.return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (i32) -> i32, sym_name = "clz_i32"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i32>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i32>) -> i32
    %1 = "wasmssa.clz"(%0) : (i32) -> i32
    "wasmssa.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_1 {
            input: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> f64, sym_name = "promote_f32_to_f64", arg_attrs = []}> ({
    %0 = "wasmssa.const"() <{value = 3.140000e+00 : f32}> : () -> f32
    %1 = "wasmssa.promote"(%0) : (f32) -> f64
    "wasmssa.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  wasmssa.func @promote_f32_to_f64() -> f64 {
    %0 = wasmssa.const 3.140000e+00 : f32
    %1 = wasmssa.promote %0 : f32 to f64
    wasmssa.return %1 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{arg_attrs = [], functionType = () -> f64, sym_name = "promote_f32_to_f64"}> ({
    %0 = "wasmssa.const"() <{value = 3.140000e+00 : f32}> : () -> f32
    %1 = "wasmssa.promote"(%0) : (f32) -> f64
    "wasmssa.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_variant_hand_cover_0 {
            input: r#"wasmssa.func @f() -> (i32 {wa.x}) {
  %c = wasmssa.const 1 : i32
  wasmssa.return %c : i32
}
"#,
            custom: r#"module {
  wasmssa.func @f() -> (i32 {wa.x}) {
    %0 = wasmssa.const 1 : i32
    wasmssa.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> i32, res_attrs = [{wa.x}], sym_name = "f"}> ({
    %0 = "wasmssa.const"() <{value = 1 : i32}> : () -> i32
    "wasmssa.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
