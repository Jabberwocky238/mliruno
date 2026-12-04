#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.return`: Function return operation
///
/// The `emitc.return` operation represents a return operation within a function.
/// The operation takes zero or exactly one operand and produces no results.
/// The operand number and type must match the signature of the function
/// that contains the operation.
///
/// Example:
///
/// ```mlir
/// emitc.func @foo() -> (i32) {
///   ...
///   emitc.return %0 : i32
/// }
/// ```
#[mlir::op(
    "emitc.return",
    format = "attr-dict ($operand^ `:` type($operand))?",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasParent = [FuncOp],
        IsTerminator,
        ReturnLike
    ),
    effects()
)]
pub struct ReturnOp<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    pub operand_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept return_accept_0 {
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
        accept return_accept_1 {
            input: r#"emitc.file "file_one" {
  emitc.func @func_one(%arg: f32) {
    emitc.return
  }
}

emitc.file "file_two" {
  emitc.func @func_two(%arg: f32) {
    emitc.return
  }
}
"#,
            custom: r#"module {
  emitc.file "file_one" {
    func @func_one(%arg0: f32) {
      return
    }
  }
  emitc.file "file_two" {
    func @func_two(%arg0: f32) {
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.file"() <{id = "file_one"}> ({
    "emitc.func"() <{function_type = (f32) -> (), sym_name = "func_one"}> ({
    ^bb0(%arg1: f32):
      "emitc.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
  "emitc.file"() <{id = "file_two"}> ({
    "emitc.func"() <{function_type = (f32) -> (), sym_name = "func_two"}> ({
    ^bb0(%arg0: f32):
      "emitc.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept return_accept_2 {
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
        accept return_cover_0 {
            input: r#"emitc.func @bar(%arg0: i32) -> i32 {
    emitc.return %arg0 : i32
}
"#,
            custom: r#"module {
  emitc.func @bar(%arg0: i32) -> i32 {
    return %arg0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.func"() <{function_type = (i32) -> i32, sym_name = "bar"}> ({
  ^bb0(%arg0: i32):
    "emitc.return"(%arg0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
