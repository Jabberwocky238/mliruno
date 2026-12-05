#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.global`: A global variable
///
/// The `emitc.global` operation declares or defines a named global variable.
/// The backing memory for the variable is allocated statically and described by
/// the variable's type, which must be an EmitC type.
/// Optionally, an `initial_value` can be provided.
/// Internal linkage can be specified using the `static_specifier` unit attribute
/// and external linkage can be specified using the `extern_specifier` unit attribute.
/// Note that the default linkage without those two keywords depends on whether
/// the target is C or C++ and whether the global variable is `const`.
/// The global variable can also be marked constant using the `const_specifier`
/// unit attribute. Writing to such constant global variables is
/// undefined.
///
/// The global variable can be accessed by using the `emitc.get_global` to
/// retrieve the value for the global variable.
///
/// Example:
///
/// ```mlir
/// // Global variable with an initial value.
/// emitc.global @x : !emitc.array<2xf32> = dense<0.0>
/// // Global variable with an initial values.
/// emitc.global @x : !emitc.array<3xi32> = dense<[0, 1, 2]>
/// // Global variable with an opaque initial value.
/// emitc.global @x : !emitc.opaque<"char"> = #emitc.opaque<"CHAR_MIN">
/// // External global variable
/// emitc.global extern @x : !emitc.array<2xf32>
/// // Constant global variable with internal linkage
/// emitc.global static const @x : i32 = 0
/// ```
#[mlir::op(
    "emitc.global",
    format = "(`extern` $extern_specifier^)? (`static` $static_specifier^)? (`const` $const_specifier^)? $sym_name `:` custom<EmitCGlobalOpTypeAndInitialValue>($type, $initial_value) attr-dict",
    ods(
        "sym_name" = C::Str,
        "type" = C::Type(None),
        "extern_specifier" = C::Unit,
        "static_specifier" = C::Unit,
        "const_specifier" = C::Unit
    )
)]
pub struct GlobalOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub initial_value: Option<Attribute<'a>>,
    pub extern_specifier: bool,
    pub static_specifier: bool,
    pub const_specifier: bool,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept global_accept_0 {
            input: r#"module attributes { } {
  emitc.global static const @global_arr : !emitc.array<1xi8> = dense<0>
  emitc.func @foo() {
    %0 = emitc.get_global @global_arr : !emitc.array<1xi8>
    emitc.return
  }
}
"#,
            custom: r#"module {
  emitc.global static const @global_arr : !emitc.array<1xi8> = dense<0>
  emitc.func @foo() {
    %0 = get_global @global_arr : !emitc.array<1xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.global"() <{const_specifier, initial_value = dense<0> : tensor<1xi8>, static_specifier, sym_name = "global_arr", type = !emitc.array<1xi8>}> : () -> ()
  "emitc.func"() <{function_type = () -> (), sym_name = "foo"}> ({
    %0 = "emitc.get_global"() <{name = @global_arr}> : () -> !emitc.array<1xi8>
    "emitc.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept global_accept_1 {
            input: r#"module attributes { } {
  emitc.global static const @global_arr : !emitc.array<1xi8> = dense<0>
  emitc.func @foo() {
    %0 = emitc.get_global @global_arr : !emitc.array<1xi8>
    %1 = emitc.get_global @global_arr : !emitc.array<1xi8>
    emitc.return
  }
}
"#,
            custom: r#"module {
  emitc.global static const @global_arr : !emitc.array<1xi8> = dense<0>
  emitc.func @foo() {
    %0 = get_global @global_arr : !emitc.array<1xi8>
    %1 = get_global @global_arr : !emitc.array<1xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.global"() <{const_specifier, initial_value = dense<0> : tensor<1xi8>, static_specifier, sym_name = "global_arr", type = !emitc.array<1xi8>}> : () -> ()
  "emitc.func"() <{function_type = () -> (), sym_name = "foo"}> ({
    %0 = "emitc.get_global"() <{name = @global_arr}> : () -> !emitc.array<1xi8>
    %1 = "emitc.get_global"() <{name = @global_arr}> : () -> !emitc.array<1xi8>
    "emitc.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept global_accept_2 {
            input: r#"module attributes { } {
  emitc.global static const @global_arr : !emitc.array<1xi8> = dense<0>
  emitc.global static const @global_arr2 : !emitc.array<1xi8> = dense<0>
  emitc.func @foo() {
    %0 = emitc.get_global @global_arr : !emitc.array<1xi8>
    emitc.return
  }
}
"#,
            custom: r#"module {
  emitc.global static const @global_arr : !emitc.array<1xi8> = dense<0>
  emitc.global static const @global_arr2 : !emitc.array<1xi8> = dense<0>
  emitc.func @foo() {
    %0 = get_global @global_arr : !emitc.array<1xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.global"() <{const_specifier, initial_value = dense<0> : tensor<1xi8>, static_specifier, sym_name = "global_arr", type = !emitc.array<1xi8>}> : () -> ()
  "emitc.global"() <{const_specifier, initial_value = dense<0> : tensor<1xi8>, static_specifier, sym_name = "global_arr2", type = !emitc.array<1xi8>}> : () -> ()
  "emitc.func"() <{function_type = () -> (), sym_name = "foo"}> ({
    %0 = "emitc.get_global"() <{name = @global_arr}> : () -> !emitc.array<1xi8>
    "emitc.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept global_cover_0 {
            input: r#"emitc.global @uninit : i32
"#,
            custom: r#"module {
  emitc.global @uninit : i32
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.global"() <{sym_name = "uninit", type = i32}> : () -> ()
}) : () -> ()

"#,
        }
        accept global_cover_1 {
            input: r#"emitc.global extern @external_linkage : i32
"#,
            custom: r#"module {
  emitc.global extern @external_linkage : i32
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.global"() <{extern_specifier, sym_name = "external_linkage", type = i32}> : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for GlobalOp<'a> {}
