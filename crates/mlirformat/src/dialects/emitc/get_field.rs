#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.get_field`: Obtain access to a field within a class instance
///
/// The `emitc.get_field` operation retrieves the lvalue of a
/// named field from a given class instance.
///
/// Example:
///
/// ```mlir
/// %0 = get_field @fieldName0 : !emitc.array<1xf32>
/// ```
#[mlir::op(
    "emitc.get_field",
    format = "$field_name `:` type($result) attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasAncestor = ClassOp
    ),
    effects(),
    ods("field_name" = C::FlatSymbolRef)
)]
pub struct GetFieldOp<'a> {
    pub field_name: Attribute<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept get_field_upstream {
            input: r#"emitc.class @mainClass {
  emitc.field @fieldName0 : !emitc.array<2xf32> = dense<0.0> {attrs = {emitc.name_hint = "another_feature"}}
  emitc.func @get_fieldName0() {
    %0 = emitc.get_field @fieldName0 : !emitc.array<2xf32>
    return
  }
}
"#,
            custom: r#"module {
  emitc.class @mainClass {
    emitc.field @fieldName0 : !emitc.array<2xf32> = dense<0.000000e+00> {attrs = {emitc.name_hint = "another_feature"}}
    emitc.func @get_fieldName0() {
      %0 = get_field @fieldName0 : !emitc.array<2xf32>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.class"() <{class_type = 0 : i32, sym_name = "mainClass"}> ({
    "emitc.field"() <{initial_value = dense<0.000000e+00> : tensor<2xf32>, sym_name = "fieldName0", type = !emitc.array<2xf32>}> {attrs = {emitc.name_hint = "another_feature"}} : () -> ()
    "emitc.func"() <{function_type = () -> (), sym_name = "get_fieldName0"}> ({
      %0 = "emitc.get_field"() <{field_name = @fieldName0}> : () -> !emitc.array<2xf32>
      "emitc.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
