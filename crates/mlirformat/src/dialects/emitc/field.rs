#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.field`: A field within a class
///
/// The `emitc.field` operation declares a named field within an `emitc.class`
/// operation. The field's type must be an EmitC type.
///
/// Example:
///
/// ```mlir
/// // Example with an attribute:
/// emitc.field @fieldName0 : !emitc.array<1xf32>  {emitc.opaque = "another_feature"}
/// // Example with no attribute:
/// emitc.field @fieldName0 : !emitc.array<1xf32>
/// // Example with an initial value:
/// emitc.field @fieldName0 : !emitc.array<1xf32> = dense<0.0>
/// // Example with an initial value and attributes:
/// emitc.field @fieldName0 : !emitc.array<1xf32> = dense<0.0> {
///   emitc.opaque = "input_tensor"}
/// ```
#[mlir::op(
    "emitc.field",
    format = "$sym_name `:` custom<EmitCFieldOpTypeAndInitialValue>($type, $initial_value) attr-dict",
    ods(
        "sym_name" = C::Str,
        "type" = C::Type(None)
    )
)]
pub struct FieldOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub initial_value: Option<Attribute<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept field_upstream {
            input: r#"emitc.class struct @return_i32_i32 {
  emitc.field @field0 : i32
  emitc.field @field1 : i32
}
"#,
            custom: r#"module {
  emitc.class struct @return_i32_i32 {
    emitc.field @field0 : i32
    emitc.field @field1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.class"() <{class_type = 1 : i32, sym_name = "return_i32_i32"}> ({
    "emitc.field"() <{sym_name = "field0", type = i32}> : () -> ()
    "emitc.field"() <{sym_name = "field1", type = i32}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept field_cover_0 {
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

impl<'a> crate::SymbolOpInterface<'a> for FieldOp<'a> {}
