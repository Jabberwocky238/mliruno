#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.class`: Represents a C++ class definition, encapsulating fields and methods.
///
/// The `emitc.class` operation defines a C++ class, acting as a container
/// for its data fields (`emitc.field`) and methods (`emitc.func`).
/// It creates a distinct scope, isolating its contents from the surrounding
/// MLIR region, similar to how C++ classes encapsulate their internals.
///
/// Example:
///
/// ```mlir
/// emitc.class @modelClass {
///   emitc.field @fieldName0 : !emitc.array<1xf32> = {emitc.opaque = "input_tensor"}
///   emitc.func @execute() {
///     %0 = "emitc.constant"() <{value = 0 : index}> : () -> !emitc.size_t
///     %1 = get_field @fieldName0 : !emitc.array<1xf32>
///     %2 = subscript %1[%0] : (!emitc.array<1xf32>, !emitc.size_t) -> !emitc.lvalue<f32>
///     return
///   }
/// }
/// // Class with a final specifer
/// emitc.class final @modelClass {
///   emitc.field @fieldName0 : !emitc.array<1xf32> = {emitc.opaque = "input_tensor"}
///   emitc.func @execute() {
///     %0 = "emitc.constant"() <{value = 0 : index}> : () -> !emitc.size_t
///     %1 = get_field @fieldName0 : !emitc.array<1xf32>
///     %2 = subscript %1[%0] : (!emitc.array<1xf32>, !emitc.size_t) -> !emitc.lvalue<f32>
///     return
///   }
/// }
/// ```
#[mlir::op(
    "emitc.class",
    format = "($class_type^)? (`final` $final_specifier^)? $sym_name attr-dict-with-keyword $body",
    traits(
        AutomaticAllocationScope,
        HasOnlyGraphRegion,
        IsIsolatedFromAbove,
        NoTerminator,
        SingleBlock,
        SymbolTable
    ),
    ods(
        "sym_name" = C::Str,
        "final_specifier" = C::Unit,
        "class_type" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: Some(&[
                0,
                1,
                2
            ])
        }
    )
)]
pub struct ClassOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub final_specifier: bool,
    #[attr(int = "i32", default = "0")]
    pub class_type: Option<ClassType>,
    pub body: RegionId,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept class_upstream {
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
        accept class_cover_0 {
            input: r#"emitc.class final @finalClass {
  emitc.field @fieldName0 : !emitc.array<1xf32>
  emitc.field @fieldName1 : !emitc.array<1xf32>
  emitc.func @execute() {
    %0 = "emitc.constant"() <{value = 0 : index}> : () -> !emitc.size_t
    %1 = get_field @fieldName0 : !emitc.array<1xf32>
    %2 = get_field @fieldName1 : !emitc.array<1xf32>
    %3 = subscript %1[%0] : (!emitc.array<1xf32>, !emitc.size_t) -> !emitc.lvalue<f32>
    return
  }
}
"#,
            custom: r#"module {
  emitc.class final @finalClass {
    emitc.field @fieldName0 : !emitc.array<1xf32>
    emitc.field @fieldName1 : !emitc.array<1xf32>
    emitc.func @execute() {
      %0 = "emitc.constant"() <{value = 0 : index}> : () -> !emitc.size_t
      %1 = get_field @fieldName0 : !emitc.array<1xf32>
      %2 = get_field @fieldName1 : !emitc.array<1xf32>
      %3 = subscript %1[%0] : (!emitc.array<1xf32>, !emitc.size_t) -> !emitc.lvalue<f32>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.class"() <{class_type = 0 : i32, final_specifier, sym_name = "finalClass"}> ({
    "emitc.field"() <{sym_name = "fieldName0", type = !emitc.array<1xf32>}> : () -> ()
    "emitc.field"() <{sym_name = "fieldName1", type = !emitc.array<1xf32>}> : () -> ()
    "emitc.func"() <{function_type = () -> (), sym_name = "execute"}> ({
      %0 = "emitc.constant"() <{value = 0 : index}> : () -> !emitc.size_t
      %1 = "emitc.get_field"() <{field_name = @fieldName0}> : () -> !emitc.array<1xf32>
      %2 = "emitc.get_field"() <{field_name = @fieldName1}> : () -> !emitc.array<1xf32>
      %3 = "emitc.subscript"(%1, %0) : (!emitc.array<1xf32>, !emitc.size_t) -> !emitc.lvalue<f32>
      "emitc.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for ClassOp<'a> {}
