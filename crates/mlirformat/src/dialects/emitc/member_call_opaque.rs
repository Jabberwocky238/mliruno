#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.member_call_opaque`: Opaque member call operation
///
/// The `emitc.member_call_opaque` operation represents a C++ member function
/// call. It takes a receiver operand, a callee string attribute (the method
/// name), and variadic operands for arguments.
///
/// The call allows specifying order of operands and attributes in the call as
/// follows:
/// - integer value of index type refers to an argument operand;
/// - attribute which will get lowered to constant value in call;
///
/// Example:
///
/// ```mlir
/// %0 = emitc.member_call_opaque %receiver "method" (%arg0, %arg1) : !emitc.opaque<"MyClass">, (i32, i32) -> i32
/// ```
#[mlir::op(
    "emitc.member_call_opaque",
    format = "$receiver $callee `(` $arg_operands `)` prop-dict attr-dict `:` type($receiver) `,` functional-type($arg_operands, $result)",
    results(result),
    ods("callee" = C::Str)
)]
pub struct MemberCallOpaqueOp<'a> {
    #[slot(receiver_ty)]
    pub receiver: ValueId,
    #[slot(arg_operands_ty)]
    pub arg_operands: Vec<ValueId>,
    pub callee: Attribute<'a>,
    pub args: Option<Attribute<'a>>,
    pub template_args: Option<Attribute<'a>>,
    pub receiver_ty: Type<'a>,
    pub arg_operands_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept member_call_opaque_accept_0 {
            input: r#"func.func @member_call(%arg0 : !emitc.opaque<"MyClass">) {
  %0 = emitc.member_call_opaque %arg0 "method" () : !emitc.opaque<"MyClass">, () -> i32
  return
}

func.func @member_call_args(%arg0 : !emitc.opaque<"MyClass">, %arg1 : i32) {
  %0 = emitc.member_call_opaque %arg0 "method" (%arg1) : !emitc.opaque<"MyClass">, (i32) -> i32
  return
}

func.func @member_call_template_args(%arg0 : !emitc.opaque<"MyClass">) {
  %0 = emitc.member_call_opaque %arg0 "method" () <{template_args = [i32]}> : !emitc.opaque<"MyClass">, () -> i32
  return
}

func.func @member_call_reorder(%arg0 : !emitc.opaque<"MyClass">, %arg1 : i32, %arg2 : i32) {
  %0 = emitc.member_call_opaque %arg0 "method" (%arg1, %arg2) <{args = [1 : index, 0 : index]}> : !emitc.opaque<"MyClass">, (i32, i32) -> i32
  return
}

func.func @member_call_lvalue_arg(%arg0 : !emitc.opaque<"MyClass">, %arg1 : !emitc.lvalue<i32>) {
  %0 = emitc.member_call_opaque %arg0 "method" (%arg1) : !emitc.opaque<"MyClass">, (!emitc.lvalue<i32>) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @member_call(%arg0: !emitc.opaque<"MyClass">) {
    %0 = emitc.member_call_opaque %arg0 "method"()  : !emitc.opaque<"MyClass">, () -> i32
    return
  }
  func.func @member_call_args(%arg0: !emitc.opaque<"MyClass">, %arg1: i32) {
    %0 = emitc.member_call_opaque %arg0 "method"(%arg1)  : !emitc.opaque<"MyClass">, (i32) -> i32
    return
  }
  func.func @member_call_template_args(%arg0: !emitc.opaque<"MyClass">) {
    %0 = emitc.member_call_opaque %arg0 "method"() <{template_args = [i32]}> : !emitc.opaque<"MyClass">, () -> i32
    return
  }
  func.func @member_call_reorder(%arg0: !emitc.opaque<"MyClass">, %arg1: i32, %arg2: i32) {
    %0 = emitc.member_call_opaque %arg0 "method"(%arg1, %arg2) <{args = [1 : index, 0 : index]}> : !emitc.opaque<"MyClass">, (i32, i32) -> i32
    return
  }
  func.func @member_call_lvalue_arg(%arg0: !emitc.opaque<"MyClass">, %arg1: !emitc.lvalue<i32>) {
    %0 = emitc.member_call_opaque %arg0 "method"(%arg1)  : !emitc.opaque<"MyClass">, (!emitc.lvalue<i32>) -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!emitc.opaque<"MyClass">) -> (), sym_name = "member_call"}> ({
  ^bb0(%arg8: !emitc.opaque<"MyClass">):
    %4 = "emitc.member_call_opaque"(%arg8) <{callee = "method"}> : (!emitc.opaque<"MyClass">) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.opaque<"MyClass">, i32) -> (), sym_name = "member_call_args"}> ({
  ^bb0(%arg6: !emitc.opaque<"MyClass">, %arg7: i32):
    %3 = "emitc.member_call_opaque"(%arg6, %arg7) <{callee = "method"}> : (!emitc.opaque<"MyClass">, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.opaque<"MyClass">) -> (), sym_name = "member_call_template_args"}> ({
  ^bb0(%arg5: !emitc.opaque<"MyClass">):
    %2 = "emitc.member_call_opaque"(%arg5) <{callee = "method", template_args = [i32]}> : (!emitc.opaque<"MyClass">) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.opaque<"MyClass">, i32, i32) -> (), sym_name = "member_call_reorder"}> ({
  ^bb0(%arg2: !emitc.opaque<"MyClass">, %arg3: i32, %arg4: i32):
    %1 = "emitc.member_call_opaque"(%arg2, %arg3, %arg4) <{args = [1 : index, 0 : index], callee = "method"}> : (!emitc.opaque<"MyClass">, i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!emitc.opaque<"MyClass">, !emitc.lvalue<i32>) -> (), sym_name = "member_call_lvalue_arg"}> ({
  ^bb0(%arg0: !emitc.opaque<"MyClass">, %arg1: !emitc.lvalue<i32>):
    %0 = "emitc.member_call_opaque"(%arg0, %arg1) <{callee = "method"}> : (!emitc.opaque<"MyClass">, !emitc.lvalue<i32>) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept member_call_opaque_cover_0 {
            input: r#"func.func @emitc_member_call_lvalue_arg(%arg0 : !emitc.opaque<"MyClass">) {
  %0 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
  emitc.member_call_opaque %arg0 "method" (%0) : !emitc.opaque<"MyClass">, (!emitc.lvalue<i32>) -> ()
  return
}
// CPP-DEFAULT: void emitc_member_call_lvalue_arg(MyClass [[V0:[^ ]*]]) {
// CPP-DEFAULT-NEXT: int32_t [[V1:[^ ]*]];
// CPP-DEFAULT-NEXT: [[V0]].method([[V1]]);
"#,
            custom: r#"module {
  func.func @emitc_member_call_lvalue_arg(%arg0: !emitc.opaque<"MyClass">) {
    %0 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
    emitc.member_call_opaque %arg0 "method"(%0)  : !emitc.opaque<"MyClass">, (!emitc.lvalue<i32>) -> ()
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!emitc.opaque<"MyClass">) -> (), sym_name = "emitc_member_call_lvalue_arg"}> ({
  ^bb0(%arg0: !emitc.opaque<"MyClass">):
    %0 = "emitc.variable"() <{value = #emitc.opaque<"">}> : () -> !emitc.lvalue<i32>
    "emitc.member_call_opaque"(%arg0, %0) <{callee = "method"}> : (!emitc.opaque<"MyClass">, !emitc.lvalue<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
