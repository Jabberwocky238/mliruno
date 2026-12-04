#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.call_opaque`: Opaque call operation
///
/// The `emitc.call_opaque` operation represents a C++ function call. The callee
/// can be an arbitrary non-empty string. The call allows specifying order
/// of operands and attributes in the call as follows:
///
/// - integer value of index type refers to an operand;
/// - attribute which will get lowered to constant value in call;
///
/// Example:
///
/// ```mlir
/// // Custom form defining a call to `foo()`.
/// %0 = emitc.call_opaque "foo" () : () -> i32
///
/// // Generic form of the same operation.
/// %0 = "emitc.call_opaque"() {callee = "foo"} : () -> i32
/// ```
#[mlir::op(
    "emitc.call_opaque",
    format = "$callee `(` $arg_operands `)` prop-dict attr-dict `:` functional-type($arg_operands, $result)",
    results(result),
    ods("callee" = C::Str)
)]
pub struct CallOpaqueOp<'a> {
    #[slot(arg_operands_ty)]
    pub arg_operands: Vec<ValueId>,
    pub callee: Attribute<'a>,
    pub args: Option<Attribute<'a>>,
    pub template_args: Option<Attribute<'a>>,
    pub arg_operands_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept call_opaque_accept_0 {
            input: r#"func.func @foo(%arg0: i32) {
  emitc.call_opaque "bar"(%arg0) : (i32) -> ()
  return
}
"#,
            custom: r#"module {
  func.func @foo(%arg0: i32) {
    emitc.call_opaque "bar"(%arg0)  : (i32) -> ()
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "foo"}> ({
  ^bb0(%arg0: i32):
    "emitc.call_opaque"(%arg0) <{callee = "bar"}> : (i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept call_opaque_accept_1 {
            input: r#"emitc.func @foo(%arg0 : !emitc.array<1xf32>) {
  emitc.call_opaque "bar" (%arg0) : (!emitc.array<1xf32>) -> ()
  emitc.return
}
"#,
            custom: r#"module {
  emitc.func @foo(%arg0: !emitc.array<1xf32>) {
    call_opaque "bar"(%arg0)  : (!emitc.array<1xf32>) -> ()
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.func"() <{function_type = (!emitc.array<1xf32>) -> (), sym_name = "foo"}> ({
  ^bb0(%arg0: !emitc.array<1xf32>):
    "emitc.call_opaque"(%arg0) <{callee = "bar"}> : (!emitc.array<1xf32>) -> ()
    "emitc.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept call_opaque_accept_2 {
            input: r#"func.func @opaque_attrs() {
  emitc.call_opaque "f"() <{args = [#emitc.opaque<"attr">]}> : () -> ()
  emitc.call_opaque "f"() <{args = [#emitc.opaque<"\"quoted_attr\"">]}> : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @opaque_attrs() {
    emitc.call_opaque "f"() <{args = [#emitc.opaque<"attr">]}> : () -> ()
    emitc.call_opaque "f"() <{args = [#emitc.opaque<"\22quoted_attr\22">]}> : () -> ()
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "opaque_attrs"}> ({
    "emitc.call_opaque"() <{args = [#emitc.opaque<"attr">], callee = "f"}> : () -> ()
    "emitc.call_opaque"() <{args = [#emitc.opaque<"\22quoted_attr\22">], callee = "f"}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept call_opaque_cover_0 {
            input: r#"func.func @call_opaque_with_template_arg() {
  emitc.call_opaque "init_tile"() {template_args = [512 : index]} : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @call_opaque_with_template_arg() {
    emitc.call_opaque "init_tile"() <{template_args = [512 : index]}> : () -> ()
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "call_opaque_with_template_arg"}> ({
    "emitc.call_opaque"() <{callee = "init_tile", template_args = [512 : index]}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept call_opaque_cover_1 {
            input: r#"func.func @test_if(%arg0: i1, %arg1: f32) {
  scf.if %arg0 {
     %0 = emitc.call_opaque "func_const"(%arg1) : (f32) -> i32
  }
  return
}
"#,
            custom: r#"module {
  func.func @test_if(%arg0: i1, %arg1: f32) {
    scf.if %arg0 {
      %0 = emitc.call_opaque "func_const"(%arg1)  : (f32) -> i32
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, f32) -> (), sym_name = "test_if"}> ({
  ^bb0(%arg0: i1, %arg1: f32):
    "scf.if"(%arg0) ({
      %0 = "emitc.call_opaque"(%arg1) <{callee = "func_const"}> : (f32) -> i32
      "scf.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
