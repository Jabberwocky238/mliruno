#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.get_global`: Obtain access to a global variable
///
/// The `emitc.get_global` operation retrieves the lvalue of a
/// named global variable. If the global variable is marked constant, assigning
/// to that lvalue is undefined.
///
/// Example:
///
/// ```mlir
/// %x = emitc.get_global @foo : !emitc.array<2xf32>
/// %y = emitc.get_global @bar : !emitc.lvalue<i32>
/// ```
#[mlir::op(
    "emitc.get_global",
    format = "$name `:` type($result) attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("name" = C::FlatSymbolRef),
    types("result" = Tp::Or(&[
        Tp::Dialect("emitc.array"),
        Tp::Dialect("emitc.lvalue")
    ]))
)]
pub struct GetGlobalOp<'a> {
    pub name: Attribute<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept get_global_accept_0 {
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
        accept get_global_accept_1 {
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
        accept get_global_accept_2 {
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
    }
}
